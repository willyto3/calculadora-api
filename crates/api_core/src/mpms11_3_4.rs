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
//! - Escenarios 1 a 3 (§6.2 a §6.4), para quien mezcla y mide: volumen, densidad y % de etanol de
//!   la mezcla con los dos componentes medidos (1), con la mezcla y el etanol medidos y la
//!   densidad de la gasolina base (2), o con la densidad de la mezcla en flujo (3).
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

/// Un CPL cero, negativo o infinito (presión enorme) no es un resultado.
fn checked_cpl(cpl: f64, p_psig: f64) -> Result<f64> {
    if cpl.is_finite() && cpl > 0.0 {
        Ok(cpl)
    } else {
        Err(OutOfRange(RangeError::Pressure { p_psig }))
    }
}

/// CTL, CPL y CTPL de la mezcla de `t_f` (°F) y `p_psig` a 60 °F y 0 psig.
///
/// Fuera de las temperaturas de MPMS 11.1 (§11.1.6.1 paso 1), o con una presión tan alta que el CPL
/// pierde sentido, da error.
pub fn blend_factors(phi: f64, rho60_bob: f64, t_f: f64, p_psig: f64) -> Result<BlendFactors> {
    m::check_t_p(t_f, 0.0)?;
    let bob = m::type1(rho60_bob, t_f, p_psig, Group::Product, None)?;
    let alpha60_bob = m::type1(rho60_bob, 60.0, 0.0, Group::Product, None)?.alpha60;
    let excess = excess_alpha(phi);
    let alpha60_bge = (1.0 - phi) * alpha60_bob + phi * ALPHA60_ETHANOL + excess;
    let ctl = m::type1(rho60_bob, t_f, 0.0, Group::Product, Some(alpha60_bge))?.ctl;
    let fs_e = fs_ethanol(t_f);
    let fs_bge = phi * fs_e + (1.0 - phi) * bob.fp_psi;
    let cpl = checked_cpl(1.0 / (1.0 - 1e-5 * fs_bge * p_psig.max(0.0)), p_psig)?;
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

/// Criterio de convergencia de los escenarios 2 (§6.3.2 paso 11) y 3 (§6.4.2 paso 15).
pub const BLENDING_TOL: f64 = 1e-7;
/// Densidades de la gasolina base que acepta el escenario 3 (§6.4.2 pasos 7 y 10), kg/m³, y la
/// que se pone para seguir iterando cuando la calculada queda fuera.
pub const SCENARIO3_BOB_RANGE: std::ops::RangeInclusive<f64> = 700.0..=800.0;
pub const SCENARIO3_BOB_DEFAULT: f64 = 750.0;

/// Por qué no hay resultado en los escenarios 1 a 3.
#[derive(Debug, Clone, PartialEq)]
pub enum BlendingError {
    /// Un dato no es válido o queda fuera del rango de MPMS 11.1.
    Range(OutOfRange),
    /// El etanol pesa u ocupa tanto o más que la mezcla: no queda gasolina base (§6.4.2 paso 10).
    NoBase,
    /// Escenario 3: la densidad de la gasolina base que sale de la masa no está entre 700 y 800
    /// kg/m³. La norma sigue con 750, pero entonces el volumen «converge» sin que esa densidad
    /// cuadre con la masa: no se da como resultado.
    BaseDensity(f64),
    /// No converge.
    NotConverged,
}

impl From<OutOfRange> for BlendingError {
    fn from(e: OutOfRange) -> Self {
        BlendingError::Range(e)
    }
}

/// Condición de una corriente: °F y psig.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlowCondition {
    pub t_f: f64,
    pub p_psig: f64,
}

/// Etanol medido: volumen a su t y P, y densidad a 60 °F (kg/m³). Volúmenes en cualquier unidad,
/// la misma para todo el cálculo (la norma pide m³, §6.1; solo entran como razones y masas
/// relativas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EthanolStream {
    pub volume: f64,
    pub at: FlowCondition,
    pub rho60: f64,
}

/// Una vuelta del escenario 2 (Tabla 5).
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario2Step {
    /// V60 de la gasolina base al empezar (paso 3).
    pub v60_bob_start: f64,
    /// Fracción ideal de etanol (paso 4) y volumen en exceso (paso 5).
    pub phi: f64,
    pub excess_volume: f64,
    /// % de etanol en volumen (paso 6).
    pub volume_percent: f64,
    /// ρ60 de la mezcla (paso 7), kg/m³.
    pub rho60_bge: f64,
    /// CTPL (paso 8) y V60 de la mezcla (paso 9).
    pub ctpl_bge: f64,
    pub v60_bge: f64,
    /// V60 de la gasolina base por masa (paso 10) y convergencia (paso 11).
    pub v60_bob: f64,
    pub convergence: f64,
}

/// Una vuelta del escenario 3 (Tabla 7).
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario3Step {
    /// ρ60 de la mezcla al empezar (paso 3), kg/m³, y su V60 por masa (paso 4).
    pub rho60_bge_start: f64,
    pub v60_bge_mass: f64,
    /// % de etanol en volumen (paso 6).
    pub volume_percent: f64,
    /// Volumen en exceso (paso 8) y V60 de la gasolina base (paso 9).
    pub excess_volume: f64,
    pub v60_bob: f64,
    /// ρ60 de la gasolina base por masa (paso 10), kg/m³, antes de cambiarla por 750.
    pub rho60_bob_mass: f64,
    /// Fracción ideal de etanol (paso 11) y CTPL de la mezcla (paso 12).
    pub phi: f64,
    pub ctpl_bge: f64,
    /// ρ60 (paso 13) y V60 (paso 14) de la mezcla por CTPL, y convergencia (paso 15).
    pub rho60_bge: f64,
    pub v60_bge: f64,
    pub convergence: f64,
}

/// Vueltas de la iteración, según el escenario.
#[derive(Debug, Clone, PartialEq)]
pub enum BlendingSteps {
    /// Escenario 1: directo, sin iterar.
    Direct,
    Two(Vec<Scenario2Step>),
    Three(Vec<Scenario3Step>),
}

/// Resultado de los escenarios 1 a 3 (Tablas 3, 4 y 6), sin redondear (§5.4).
#[derive(Debug, Clone, PartialEq)]
pub struct Blending {
    pub ctpl_ethanol: f64,
    pub v60_ethanol: f64,
    /// Densidad a 60 °F de la gasolina base: dato en 1 y 2, resultado en 3.
    pub rho60_bob: f64,
    pub v60_bob: f64,
    /// CTPL de la gasolina base a su t y P y volumen a esa condición (`None` si no se dio).
    pub ctpl_bob: Option<f64>,
    pub v_bob: Option<f64>,
    /// Fracción ideal de etanol (Ec. 1), volumen en exceso y % en volumen de la mezcla (Ec. 2).
    pub phi: f64,
    pub excess_volume: f64,
    pub volume_percent: f64,
    /// Factores de la mezcla a su t y P.
    pub factors: BlendFactors,
    /// Mezcla: ρ60, V60, y densidad y volumen a su t y P.
    pub rho60_bge: f64,
    pub v60_bge: f64,
    pub rho_bge: f64,
    pub v_bge: f64,
    pub steps: BlendingSteps,
}

/// Fracción ideal de etanol (Ec. 1).
pub fn ideal_fraction(v60_ethanol: f64, v60_bob: f64) -> f64 {
    v60_ethanol / (v60_ethanol + v60_bob)
}

/// ρ60 de la mezcla a partir de las de sus componentes y el volumen en exceso (§6.2.2 paso 10
/// y §6.3.2 paso 7), kg/m³. `volume_percent` es el % en volumen de la mezcla (Ec. 2).
pub fn blend_rho60(volume_percent: f64, excess: f64, rho60_bob: f64, rho60_ethanol: f64) -> f64 {
    let x = volume_percent / 100.0 * (1.0 + excess);
    ((1.0 - x) * rho60_bob + x * rho60_ethanol) / (1.0 + excess)
}

/// CTPL del etanol desnaturalizado (95 a 99 %) a 60 °F, con MPMS 11.3.3 (§6.2.2 paso 1).
pub fn ethanol_ctpl(at: FlowCondition) -> Result<f64> {
    use mpms11_3_3::{EthanolBase, EthanolGrade, cpl, ctl};
    let c = ctl(
        EthanolGrade::From95To99,
        at.t_f,
        TempUnit::F,
        EthanolBase::F60,
    )?;
    Ok(c * checked_cpl(cpl(at.t_f, TempUnit::F, at.p_psig), at.p_psig)?)
}

/// CTPL de la gasolina base a 60 °F: MPMS 11.1 §11.1.6.1, productos refinados.
fn bob_ctpl(rho60: f64, at: FlowCondition) -> Result<f64> {
    let r = m::type1(rho60, at.t_f, at.p_psig, Group::Product, None)?;
    Ok(r.ctl * checked_cpl(r.cpl, at.p_psig)?)
}

fn check_positive(xs: &[f64]) -> Result<()> {
    if xs.iter().any(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if xs.iter().any(|x| *x <= 0.0) {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    Ok(())
}

fn check_condition(at: FlowCondition) -> Result<()> {
    if !at.t_f.is_finite() || !at.p_psig.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if at.p_psig < 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    m::check_t_p(at.t_f, 0.0)
}

/// Escenario 1 (§6.2): los dos componentes medidos. `v_bge` es el volumen medido de la mezcla,
/// si lo hay (pasos 8 y 9); sin él, sale de los componentes y del volumen en exceso, como en la
/// Tabla C.3.
pub fn scenario1(
    ethanol: EthanolStream,
    v_bob: f64,
    bob_at: FlowCondition,
    rho60_bob: f64,
    bge_at: FlowCondition,
    v_bge: Option<f64>,
) -> std::result::Result<Blending, BlendingError> {
    check_positive(&[ethanol.volume, ethanol.rho60, v_bob, rho60_bob])?;
    if let Some(v) = v_bge {
        check_positive(&[v])?;
    }
    for at in [ethanol.at, bob_at, bge_at] {
        check_condition(at)?;
    }
    let ctpl_ethanol = ethanol_ctpl(ethanol.at)?;
    let v60_ethanol = ctpl_ethanol * ethanol.volume;
    let ctpl_bob = bob_ctpl(rho60_bob, bob_at)?;
    let v60_bob = ctpl_bob * v_bob;
    let phi = ideal_fraction(v60_ethanol, v60_bob);
    let excess = excess_volume(phi, rho60_bob);
    let factors = blend_factors(phi, rho60_bob, bge_at.t_f, bge_at.p_psig)?;
    let (v60_bge, v_bge) = match v_bge {
        Some(v) => (factors.ctpl * v, v),
        None => {
            let v60 = (v60_ethanol + v60_bob) * (1.0 + excess);
            (v60, v60 / factors.ctpl)
        }
    };
    let volume_percent = v60_ethanol / v60_bge * 100.0;
    let rho60_bge = blend_rho60(volume_percent, excess, rho60_bob, ethanol.rho60);
    Ok(Blending {
        ctpl_ethanol,
        v60_ethanol,
        rho60_bob,
        v60_bob,
        ctpl_bob: Some(ctpl_bob),
        v_bob: Some(v_bob),
        phi,
        excess_volume: excess,
        volume_percent,
        rho60_bge,
        v60_bge,
        rho_bge: factors.ctpl * rho60_bge,
        v_bge,
        factors,
        steps: BlendingSteps::Direct,
    })
}

/// Escenario 2 (§6.3): etanol y mezcla medidos, con la densidad a 60 °F de la gasolina base.
/// `bob_at` solo hace falta para el volumen de gasolina base a su t y P (paso 12).
pub fn scenario2(
    ethanol: EthanolStream,
    rho60_bob: f64,
    bob_at: Option<FlowCondition>,
    v_bge: f64,
    bge_at: FlowCondition,
) -> std::result::Result<Blending, BlendingError> {
    check_positive(&[ethanol.volume, ethanol.rho60, rho60_bob, v_bge])?;
    for at in [Some(ethanol.at), bob_at, Some(bge_at)]
        .into_iter()
        .flatten()
    {
        check_condition(at)?;
    }
    let ctpl_ethanol = ethanol_ctpl(ethanol.at)?;
    let v60_ethanol = ctpl_ethanol * ethanol.volume;
    // Paso 3: la mezcla se dilata casi como la gasolina base.
    let mut v60_bob = v_bge * bob_ctpl(rho60_bob, bge_at)? - v60_ethanol;
    let mut steps = Vec::new();
    for _ in 0..SCENARIO4_MAX_ITER {
        if v60_bob <= 0.0 {
            return Err(BlendingError::NoBase);
        }
        let start = v60_bob;
        let phi = ideal_fraction(v60_ethanol, start);
        let excess = excess_volume(phi, rho60_bob);
        let volume_percent = blend_volume_percent(phi, excess);
        let rho60_bge = blend_rho60(volume_percent, excess, rho60_bob, ethanol.rho60);
        let factors = blend_factors(phi, rho60_bob, bge_at.t_f, bge_at.p_psig)?;
        let v60_bge = factors.ctpl * v_bge;
        v60_bob = (rho60_bge * v60_bge - ethanol.rho60 * v60_ethanol) / rho60_bob;
        let convergence = ((start - v60_bob) / v60_bob).abs();
        steps.push(Scenario2Step {
            v60_bob_start: start,
            phi,
            excess_volume: excess,
            volume_percent,
            rho60_bge,
            ctpl_bge: factors.ctpl,
            v60_bge,
            v60_bob,
            convergence,
        });
        if convergence < BLENDING_TOL && v60_bob > 0.0 {
            let ctpl_bob = bob_at.map(|at| bob_ctpl(rho60_bob, at)).transpose()?;
            return Ok(Blending {
                ctpl_ethanol,
                v60_ethanol,
                rho60_bob,
                v60_bob,
                ctpl_bob,
                v_bob: ctpl_bob.map(|c| v60_bob / c),
                phi,
                excess_volume: excess,
                volume_percent,
                rho60_bge,
                v60_bge,
                rho_bge: factors.ctpl * rho60_bge,
                v_bge,
                factors,
                steps: BlendingSteps::Two(steps),
            });
        }
    }
    Err(BlendingError::NotConverged)
}

/// Escenario 3 (§6.4): etanol y mezcla medidos, con la densidad de la mezcla a su t y P
/// (`rho_bge`, kg/m³) y sin datos de la gasolina base.
pub fn scenario3(
    ethanol: EthanolStream,
    bob_at: Option<FlowCondition>,
    v_bge: f64,
    rho_bge: f64,
    bge_at: FlowCondition,
) -> std::result::Result<Blending, BlendingError> {
    check_positive(&[ethanol.volume, ethanol.rho60, v_bge, rho_bge])?;
    for at in [Some(ethanol.at), bob_at, Some(bge_at)]
        .into_iter()
        .flatten()
    {
        check_condition(at)?;
    }
    let keep = |rho: f64| {
        if SCENARIO3_BOB_RANGE.contains(&rho) {
            rho
        } else {
            SCENARIO3_BOB_DEFAULT
        }
    };
    let ctpl_ethanol = ethanol_ctpl(ethanol.at)?;
    let v60_ethanol = ctpl_ethanol * ethanol.volume;
    let mass_bob = rho_bge * v_bge - ethanol.rho60 * v60_ethanol;
    if mass_bob <= 0.0 {
        return Err(BlendingError::NoBase);
    }
    // Paso 3: ρ60 de la mezcla como si fuera un producto refinado (MPMS 11.1 Tipo 2).
    let mut rho60_bge = m::type2(rho_bge, bge_at.t_f, bge_at.p_psig, Group::Product, None)?.rho60;
    // Pasos 5 y 7, solo en la primera vuelta.
    let mut phi = v60_ethanol * rho60_bge / (v_bge * rho_bge);
    let mut rho60_bob = keep((rho60_bge - phi * ethanol.rho60) / (1.0 - phi));
    let mut steps = Vec::new();
    for _ in 0..SCENARIO4_MAX_ITER {
        let start = rho60_bge;
        let v60_mass = v_bge * rho_bge / start;
        let volume_percent = v60_ethanol / v60_mass * 100.0;
        let excess = excess_volume(phi, rho60_bob);
        let v60_bob = v60_mass / (1.0 + excess) - v60_ethanol;
        if v60_bob <= 0.0 {
            return Err(BlendingError::NoBase);
        }
        let rho60_bob_mass = mass_bob / v60_bob;
        rho60_bob = keep(rho60_bob_mass);
        phi = ideal_fraction(v60_ethanol, v60_bob);
        let factors = blend_factors(phi, rho60_bob, bge_at.t_f, bge_at.p_psig)?;
        rho60_bge = rho_bge / factors.ctpl;
        let v60_bge = factors.ctpl * v_bge;
        let convergence = ((v60_mass - v60_bge) / v60_bge).abs();
        steps.push(Scenario3Step {
            rho60_bge_start: start,
            v60_bge_mass: v60_mass,
            volume_percent,
            excess_volume: excess,
            v60_bob,
            rho60_bob_mass,
            phi,
            ctpl_bge: factors.ctpl,
            rho60_bge,
            v60_bge,
            convergence,
        });
        if convergence < BLENDING_TOL {
            if rho60_bob != rho60_bob_mass {
                return Err(BlendingError::BaseDensity(rho60_bob_mass));
            }
            let ctpl_bob = bob_at.map(|at| bob_ctpl(rho60_bob, at)).transpose()?;
            return Ok(Blending {
                ctpl_ethanol,
                v60_ethanol,
                rho60_bob,
                v60_bob,
                ctpl_bob,
                v_bob: ctpl_bob.map(|c| v60_bob / c),
                phi,
                excess_volume: excess,
                volume_percent,
                rho60_bge,
                v60_bge,
                rho_bge,
                v_bge,
                factors,
                steps: BlendingSteps::Three(steps),
            });
        }
    }
    Err(BlendingError::NotConverged)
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
