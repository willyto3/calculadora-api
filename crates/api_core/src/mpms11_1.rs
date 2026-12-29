//! Factores de corrección de volumen (VCF = CTPL) según API MPMS 11.1-2004
//! (Adjunct de ASTM D1250-04).
//!
//! Porte a Rust de la calculadora verificada `vcf_11_1.py` del equipo. Cubre:
//!
//! - §11.1.5.1 conversión de unidades (°C → °F, kPa/bar → psig, °API/DR → kg/m³)
//! - §11.1.5.3 paso de temperatura ITS-90 → IPTS-68
//! - §11.1.5.4 redondeo (mitad al par)
//! - §11.1.6.1 Tipo 1: densidad a 60 °F → CTL, Fp, CPL, CTPL a t y P
//! - §11.1.6.2 Tipo 2: densidad observada → densidad a 60 °F (iterativo)
//! - §11.1.7.1 Tipo 1M: densidad a 15/20 °C → VCF a t y P
//! - §11.1.7.2 Tipo 2M: densidad observada (°C) → densidad a 15/20 °C
//! - §11.1.6.3 y §11.1.7.3, Tipos 3 y 3M: de la condición observada a otra
//!
//! Todo en doble precisión (f64) y sin redondear intermedios; solo el CTPL final se
//! redondea a 5 decimales (§11.1.5.4). La iteración del Tipo 2 usa Newton con derivada
//! numérica y el criterio de parada de §11.1.6.2 paso 4 (|ρo − ρ60·CTPL| < 0.000001 kg/m³,
//! máximo 15 iteraciones), igual que el script de Python.
//!
//! No incluye la corrección por dilatación del vidrio del hidrómetro (HYC): eso es
//! ASTM D1298 §10 (módulo [`crate::d1298`]). Tampoco cubre GLP/LGN (MPMS 11.2.4).

use std::fmt;

/// Densidad del agua a 60 °F, kg/m³ (§11.1.5.1).
pub const RHO_W60: f64 = 999.016;
/// Corrección de base δ60, °F (§11.1.6.1).
pub const DELTA60: f64 = 0.013_749_795_47;
/// 60 °F ITS-90 expresado en IPTS-68 (§11.1.6.1 paso 5).
pub const T60_68: f64 = 60.006_874_9;
/// Coeficientes a1..a8 del paso ITS-90 → IPTS-68 (§11.1.5.3).
const A_ITS: [f64; 8] = [
    -0.148759, -0.267408, 1.080760, 1.269056, -4.089591, -1.871251, 7.438081, -3.536296,
];
/// Tolerancia de convergencia del Tipo 2, kg/m³ (§11.1.6.2 paso 4).
const TOL_TYPE2: f64 = 1e-6;
/// Máximo de iteraciones del Tipo 2 (§11.1.6.2).
const MAX_ITER: u32 = 15;
/// Residuo máximo (kg/m³) que se acepta cuando el Tipo 2 no converge en `MAX_ITER`
/// iteraciones (caso de frontera de subgrupo). Umbral propio, no de la norma.
const MAX_RESIDUAL_UNCONVERGED: f64 = 1e-3;

/// Error de rango: la norma no define el cálculo fuera de sus límites (§11.1.2).
///
/// Lleva el motivo como [`RangeError`] para que la interfaz pueda mostrarlo en otros
/// idiomas; `Display` lo da en español.
#[derive(Debug, Clone, PartialEq)]
pub struct OutOfRange(pub RangeError);

/// Motivo de un [`OutOfRange`], con los valores que lo causaron.
#[derive(Debug, Clone, PartialEq)]
pub enum RangeError {
    /// Falta un valor numérico (vacío, NaN o infinito).
    MissingValue,
    /// Lectura de hidrómetro no válida.
    InvalidReading,
    /// ρ60 fuera de los tramos del grupo (§11.1.6.1 paso 3).
    Rho60Group { rho60: f64, group: Group },
    /// Temperatura fuera de −58 a 302 °F (§11.1.6.1 paso 1).
    Temperature { t_f: f64 },
    /// Presión mayor que 1500 psig (§11.1.6.1 paso 1).
    Pressure { p_psig: f64 },
    /// Densidad observada fuera de los límites del grupo (§11.1.6.2 paso 1).
    ObservedDensity { rho: f64, lo: f64, hi: f64 },
    /// α60 fuera de 230×10⁻⁶ a 930×10⁻⁶ 1/°F (aplicaciones especiales).
    Alpha60,
    /// ρ60 fuera de rango al terminar la iteración del Tipo 2.
    Rho60 { rho: f64 },
    /// La iteración del Tipo 2 empuja ρ60 más allá del rango del grupo (§11.1.6.2 pasos 6
    /// y 7). `limit` es el límite del grupo que se alcanzó, no una densidad calculada.
    Rho60Limit { limit: f64, group: Group },
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RangeError::MissingValue => write!(f, "falta un valor numérico"),
            RangeError::InvalidReading => write!(f, "lectura no válida"),
            RangeError::Rho60Group { rho60, group } => write!(
                f,
                "ρ60 {rho60:.4} kg/m³ fuera del rango del grupo {}",
                group.label()
            ),
            RangeError::Temperature { t_f } => write!(
                f,
                "t = {t_f} °F fuera de −58 a 302 °F (−50 a 150 °C), §11.1.6.1 paso 1"
            ),
            RangeError::Pressure { p_psig } => write!(
                f,
                "P = {p_psig:.1} psig mayor que 1500 psig, §11.1.6.1 paso 1"
            ),
            RangeError::ObservedDensity { rho, lo, hi } => write!(
                f,
                "densidad observada {rho} kg/m³ fuera de {lo}–{hi} kg/m³ (§11.1.6.2 paso 1)"
            ),
            RangeError::Alpha60 => write!(f, "α60 fuera de 230×10⁻⁶ a 930×10⁻⁶ 1/°F"),
            RangeError::Rho60 { rho } => write!(f, "ρ60 = {rho} kg/m³ fuera de rango"),
            RangeError::Rho60Limit { limit, group } => write!(
                f,
                "ρ60 quedaría fuera del rango del grupo {} (límite {limit} kg/m³), §11.1.6.2",
                group.label()
            ),
        }
    }
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fuera de rango de MPMS 11.1-2004: {}", self.0)
    }
}

impl std::error::Error for OutOfRange {}

pub type Result<T> = std::result::Result<T, OutOfRange>;

/// Grupo de producto de MPMS 11.1 (§11.1.2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Crudos generalizados (tablas A).
    Crude,
    /// Productos refinados generalizados (tablas B); el subgrupo se asigna por densidad.
    Product,
    /// Aceites lubricantes generalizados (tablas D).
    Lubricant,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::Crude, Group::Product, Group::Lubricant];

    /// Nombre en español para la interfaz.
    pub fn label(self) -> &'static str {
        match self {
            Group::Crude => "Crudo (tablas A)",
            Group::Product => "Productos refinados (tablas B)",
            Group::Lubricant => "Aceites lubricantes (tablas D)",
        }
    }

    /// Tramos (ρ60 mín., ρ60 máx., K0, K1, K2, subgrupo) de §11.1.6.1 paso 3.
    fn ranges(self) -> &'static [(f64, f64, f64, f64, f64, Subgroup)] {
        match self {
            Group::Crude => &[(610.6, 1163.5, 341.0957, 0.0, 0.0, Subgroup::Crude)],
            Group::Product => &[
                (610.6, 770.3520, 192.4571, 0.2438, 0.0, Subgroup::Gasoline),
                (
                    770.3520,
                    787.5195,
                    1489.0670,
                    0.0,
                    -0.00186840,
                    Subgroup::Transition,
                ),
                (787.5195, 838.3127, 330.3010, 0.0, 0.0, Subgroup::Jet),
                (838.3127, 1163.5, 103.8720, 0.2701, 0.0, Subgroup::FuelOil),
            ],
            Group::Lubricant => &[(800.9, 1163.5, 0.0, 0.34878, 0.0, Subgroup::Lubricant)],
        }
    }

    /// Límites de densidad observada para el Tipo 2, kg/m³ (§11.1.6.2 paso 1).
    pub(crate) fn observed_limits(self) -> (f64, f64) {
        match self {
            Group::Crude => (470.5, 1201.8),
            Group::Product => (470.4, 1209.5),
            Group::Lubricant => (714.3, 1208.3),
        }
    }

    fn rho60_limits(self) -> (f64, f64) {
        let r = self.ranges();
        (r[0].0, r[r.len() - 1].1)
    }

    /// ¿Es `rho60` justo uno de los límites del grupo? Sirve para explicar un resultado con
    /// `converged = false`: o ρ60 quedó recortado en el límite, o la iteración oscila junto a
    /// una frontera entre subgrupos (§11.1.6.2 paso 6).
    pub fn is_rho60_limit(self, rho60: f64) -> bool {
        let (lo, hi) = self.rho60_limits();
        rho60 == lo || rho60 == hi
    }
}

/// Subgrupo con el que se calcularon los coeficientes K0, K1, K2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subgroup {
    Crude,
    Gasoline,
    Transition,
    Jet,
    FuelOil,
    Lubricant,
    /// Aplicación especial (tablas C) con α60 dado.
    Special,
}

impl Subgroup {
    pub fn label(self) -> &'static str {
        match self {
            Subgroup::Crude => "crudo",
            Subgroup::Gasoline => "gasolinas",
            Subgroup::Transition => "zona de transición",
            Subgroup::Jet => "jet / queroseno",
            Subgroup::FuelOil => "fuel oil / diésel",
            Subgroup::Lubricant => "lubricantes",
            Subgroup::Special => "aplicación especial (α60 dado)",
        }
    }
}

/// Unidad de presión manométrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureUnit {
    Psig,
    Kpa,
    Bar,
}

impl PressureUnit {
    /// Pasa la presión a psig (§11.1.5.1).
    pub fn to_psig(self, p: f64) -> f64 {
        match self {
            PressureUnit::Psig => p,
            PressureUnit::Kpa => kpa_to_psi(p),
            PressureUnit::Bar => bar_to_psi(p),
        }
    }

    /// Pasa una presión en psig a esta unidad (§11.1.5.1, al revés).
    pub fn from_psig(self, p: f64) -> f64 {
        match self {
            PressureUnit::Psig => p,
            PressureUnit::Kpa => psi_to_kpa(p),
            PressureUnit::Bar => psi_to_bar(p),
        }
    }

    /// Factor para pasar Fp de 1/psi a la unidad pedida.
    fn fp_divisor(self) -> f64 {
        match self {
            PressureUnit::Psig => 1.0,
            PressureUnit::Kpa => KPA_PER_PSI,
            PressureUnit::Bar => BAR_PER_PSI,
        }
    }
}

// ---------- §11.1.5 auxiliares ----------

/// °C → °F.
pub fn c_to_f(tc: f64) -> f64 {
    1.8 * tc + 32.0
}

/// °F → °C.
pub fn f_to_c(tf: f64) -> f64 {
    (tf - 32.0) / 1.8
}

/// kPa por psi y bar por psi (§11.1.5.1).
pub const KPA_PER_PSI: f64 = 6.894757;
pub const BAR_PER_PSI: f64 = 0.06894757;

pub fn kpa_to_psi(p: f64) -> f64 {
    p / KPA_PER_PSI
}

pub fn bar_to_psi(p: f64) -> f64 {
    p / BAR_PER_PSI
}

pub fn psi_to_kpa(p: f64) -> f64 {
    p * KPA_PER_PSI
}

pub fn psi_to_bar(p: f64) -> f64 {
    p * BAR_PER_PSI
}

/// α60 en 1/°F → 1/°C (§11.1.5.1).
pub fn alpha_per_f_to_per_c(a: f64) -> f64 {
    a * 1.8
}

/// α60 en 1/°C → 1/°F (§11.1.5.1).
pub fn alpha_per_c_to_per_f(a: f64) -> f64 {
    a / 1.8
}

/// °API → kg/m³ a 60 °F.
pub fn api_to_kgm3(api: f64) -> f64 {
    141.5 * RHO_W60 / (api + 131.5)
}

/// Densidad relativa 60/60 °F → kg/m³ a 60 °F.
pub fn dr_to_kgm3(dr: f64) -> f64 {
    dr * RHO_W60
}

/// kg/m³ a 60 °F → densidad relativa 60/60 °F.
pub fn kgm3_to_dr(rho: f64) -> f64 {
    rho / RHO_W60
}

/// kg/m³ a 60 °F → °API.
pub fn kgm3_to_api(rho: f64) -> f64 {
    141.5 / (rho / RHO_W60) - 131.5
}

/// §11.1.5.3: temperatura ITS-90 (°F) → IPTS-68 (°F).
pub fn its90_to_ipts68_f(tf: f64) -> f64 {
    let tc = (tf - 32.0) / 1.8;
    let tau = tc / 630.0;
    let mut dt = 0.0;
    for a in A_ITS.iter().rev() {
        dt = (dt + a) * tau;
    }
    1.8 * (tc - dt) + 32.0
}

/// §11.1.5.4: redondea `x` al múltiplo de `inc` más cercano; si queda exactamente en la
/// mitad, al par. Conserva el signo. Igual que `redondear()` del script de Python.
pub fn round_increment(x: f64, inc: f64) -> f64 {
    let y = x.abs() / inc;
    let i = y.trunc();
    let frac = y - i;
    let r = if (frac - 0.5).abs() < (y * 1e-15).max(1e-9) {
        if i % 2.0 == 0.0 { i } else { i + 1.0 }
    } else {
        (y + 0.5).trunc()
    };
    let decimals = decimals_of(inc);
    let scale = 10f64.powi(decimals as i32);
    // `+ 0.0` quita el signo del cero: -0,001 a 2 decimales da 0,00 y no «-0,00».
    ((r * inc * scale).round() / scale).copysign(x) + 0.0
}

/// Cantidad de decimales de un incremento como 0.05 o 0.00001.
fn decimals_of(inc: f64) -> usize {
    let s = format!("{inc:.10}");
    let s = s.trim_end_matches('0');
    s.split('.').nth(1).map_or(0, str::len)
}

// ---------- §11.1.6.1 Tipo 1 ----------

/// Resultado del Tipo 1: factores a la temperatura y presión alternas.
#[derive(Debug, Clone, PartialEq)]
pub struct Type1 {
    pub subgroup: Subgroup,
    /// Temperatura en °F IPTS-68.
    pub t68: f64,
    /// Densidad base desplazada a IPTS-68 (ρ*), kg/m³.
    pub rho60_68: f64,
    /// Coeficiente de expansión térmica a 60 °F, 1/°F.
    pub alpha60: f64,
    pub ctl: f64,
    /// Factor de compresibilidad escalado Fp, en 10⁻⁵/psi.
    pub fp_psi: f64,
    pub cpl: f64,
    pub ctpl: f64,
    /// CTPL redondeado a 5 decimales (§11.1.5.4).
    pub ctpl_rounded: f64,
    /// Densidad a t y P, kg/m³.
    pub rho_tp: f64,
}

fn subgroup_coefs(group: Group, rho60: f64) -> Result<(f64, f64, f64, Subgroup)> {
    let ranges = group.ranges();
    for &(lo, hi, k0, k1, k2, sg) in ranges {
        if lo <= rho60 && rho60 < hi {
            return Ok((k0, k1, k2, sg));
        }
    }
    let &(_, hi, k0, k1, k2, sg) = ranges.last().expect("grupo sin tramos");
    if rho60 == hi {
        return Ok((k0, k1, k2, sg));
    }
    Err(OutOfRange(RangeError::Rho60Group { rho60, group }))
}

/// §11.1.6.1: ρ60 (kg/m³) → factores a `t_f` (°F ITS-90) y `p_psig`.
///
/// No revisa el rango de t y P (igual que el script); usa [`check_t_p`] si hace falta.
/// Con `alpha60 = Some(..)` usa la vía de aplicaciones especiales (tablas C).
pub fn type1(
    rho60: f64,
    t_f: f64,
    p_psig: f64,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type1> {
    let p_psig = p_psig.max(0.0);
    let t68 = its90_to_ipts68_f(t_f);
    let (subgroup, alpha, rho_s) = match alpha60 {
        None => {
            let (k0, k1, k2, sg) = subgroup_coefs(group, rho60)?;
            let a = DELTA60 / 2.0 * ((k0 / rho60 + k1) / rho60 + k2);
            let b = (2.0 * k0 + k1 * rho60) / (k0 + (k1 + k2 * rho60) * rho60);
            let rho_s = rho60
                * (1.0 + ((a * (1.0 + 0.8 * a)).exp() - 1.0) / (1.0 + a * (1.0 + 1.6 * a) * b));
            let alpha = (k0 / rho_s + k1) / rho_s + k2;
            (sg, alpha, rho_s)
        }
        Some(alpha) => {
            let rho_s = rho60 * (alpha * DELTA60 / 2.0 * (1.0 + 0.4 * alpha * DELTA60)).exp();
            (Subgroup::Special, alpha, rho_s)
        }
    };
    let dt = t68 - T60_68;
    let ctl = (-alpha * dt * (1.0 + 0.8 * alpha * (dt + DELTA60))).exp();
    let fp = (-1.9947 + 0.00013427 * t68 + (793920.0 + 2326.0 * t68) / (rho_s * rho_s)).exp();
    let cpl = 1.0 / (1.0 - 1e-5 * fp * p_psig);
    let ctpl = ctl * cpl;
    Ok(Type1 {
        subgroup,
        t68,
        rho60_68: rho_s,
        alpha60: alpha,
        ctl,
        fp_psi: fp,
        cpl,
        ctpl,
        ctpl_rounded: round_increment(ctpl, 1e-5),
        rho_tp: rho60 * ctpl,
    })
}

/// Límites de temperatura y presión de §11.1.6.1 paso 1.
pub fn check_t_p(t_f: f64, p_psig: f64) -> Result<()> {
    if !(-58.0..=302.0).contains(&t_f) {
        return Err(OutOfRange(RangeError::Temperature { t_f }));
    }
    if p_psig > 1500.0 {
        return Err(OutOfRange(RangeError::Pressure { p_psig }));
    }
    Ok(())
}

// ---------- §11.1.6.2 Tipo 2 ----------

/// Resultado del Tipo 2.
#[derive(Debug, Clone, PartialEq)]
pub struct Type2 {
    /// Densidad a 60 °F y 0 psig, kg/m³.
    pub rho60: f64,
    pub iterations: u32,
    /// `false` si no se cumplió el criterio de §11.1.6.2 en 15 iteraciones.
    pub converged: bool,
    /// Factores de la condición observada a la base.
    pub factors: Type1,
}

/// §11.1.6.2: densidad observada (kg/m³) a `t_f` (°F) y `p_psig` → ρ60 y factores.
pub fn type2(
    rho_obs: f64,
    t_f: f64,
    p_psig: f64,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type2> {
    let p_psig = p_psig.max(0.0);
    check_t_p(t_f, p_psig)?;
    let (lo, hi) = match alpha60 {
        None => {
            let (lo_o, hi_o) = group.observed_limits();
            if !(lo_o..=hi_o).contains(&rho_obs) {
                return Err(OutOfRange(RangeError::ObservedDensity {
                    rho: rho_obs,
                    lo: lo_o,
                    hi: hi_o,
                }));
            }
            group.rho60_limits()
        }
        Some(a) => {
            if !(230e-6..=930e-6).contains(&a) {
                return Err(OutOfRange(RangeError::Alpha60));
            }
            (0.0, f64::INFINITY)
        }
    };
    let mut rho = rho_obs.clamp(lo, hi);
    let mut factors = type1(rho, t_f, p_psig, group, alpha60)?;
    let mut converged = false;
    let mut iterations = 0;
    for it in 1..=MAX_ITER {
        iterations = it;
        factors = type1(rho, t_f, p_psig, group, alpha60)?;
        let err = rho_obs - rho * factors.ctpl;
        if err.abs() < TOL_TYPE2 {
            converged = true;
            break;
        }
        // Newton con derivada numérica de ρ60·CTPL respecto a ρ60.
        let h = 1e-4;
        let r2 = if rho + h <= hi { rho + h } else { rho - h };
        let deriv = match type1(r2, t_f, p_psig, group, alpha60) {
            Ok(f2) => (r2 * f2.ctpl - rho * factors.ctpl) / (r2 - rho),
            Err(_) => factors.ctpl,
        };
        rho = (rho + err / deriv).clamp(lo, hi);
    }
    if !(lo..=hi).contains(&rho) {
        return Err(OutOfRange(RangeError::Rho60 { rho }));
    }
    // §11.1.6.2 pasos 6 y 7: si tras iterar ρ60 queda fuera del rango del grupo, el
    // resultado es un error. El recorte al límite deja el residuo grande; eso no es una
    // densidad, así que se reporta como fuera de rango. Un producto refinado junto a una
    // frontera de subgrupo puede quedar oscilando sin cumplir la tolerancia con un residuo
    // mínimo: ese caso se devuelve con `converged = false`. El umbral de 0,001 kg/m³ es
    // nuestro; la norma no fija uno.
    if !converged {
        let residual = (rho_obs - rho * factors.ctpl).abs();
        if residual > MAX_RESIDUAL_UNCONVERGED {
            // ρ60 quedó recortado a uno de los límites del grupo.
            let limit = if (rho - lo).abs() <= (rho - hi).abs() {
                lo
            } else {
                hi
            };
            return Err(OutOfRange(RangeError::Rho60Limit { limit, group }));
        }
    }
    Ok(Type2 {
        rho60: rho,
        iterations,
        converged,
        factors,
    })
}

// ---------- §11.1.7 métrico ----------

/// Resultado del Tipo 2M.
#[derive(Debug, Clone, PartialEq)]
pub struct Type2M {
    /// Densidad a 60 °F, kg/m³ (los cálculos métricos pasan por 60 °F, §11.1.3.6).
    pub rho60: f64,
    /// Densidad a la base (15 o 20 °C), kg/m³.
    pub rho_base: f64,
    pub ctl: f64,
    pub cpl: f64,
    /// Fp en la unidad de presión pedida.
    pub fp: f64,
    pub ctpl: f64,
    pub ctpl_rounded: f64,
    pub subgroup: Subgroup,
    pub converged: bool,
}

/// §11.1.7.2: densidad observada a `t_c` (°C) y P → densidad a `base_c` (15 o 20 °C) y VCF.
pub fn type2m(
    rho_obs: f64,
    t_c: f64,
    base_c: f64,
    p: f64,
    p_unit: PressureUnit,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type2M> {
    let (t_f, tb_f) = (c_to_f(t_c), c_to_f(base_c));
    let p_psig = p_unit.to_psig(p.max(0.0));
    let obs = type2(rho_obs, t_f, p_psig, group, alpha60)?;
    let ctl60 = type1(obs.rho60, tb_f, 0.0, group, alpha60)?.ctl;
    let ctl = obs.factors.ctl / ctl60;
    let ctpl = ctl * obs.factors.cpl;
    Ok(Type2M {
        rho60: obs.rho60,
        rho_base: obs.rho60 * ctl60,
        ctl,
        cpl: obs.factors.cpl,
        fp: obs.factors.fp_psi / p_unit.fp_divisor(),
        ctpl,
        ctpl_rounded: round_increment(ctpl, 1e-5),
        subgroup: obs.factors.subgroup,
        converged: obs.converged,
    })
}

/// Resultado del Tipo 1M.
#[derive(Debug, Clone, PartialEq)]
pub struct Type1M {
    pub rho60: f64,
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
    pub ctpl_rounded: f64,
    /// Densidad a t y P, kg/m³.
    pub rho_tp: f64,
    pub subgroup: Subgroup,
}

/// §11.1.7.1: densidad a la base (15/20 °C) → VCF para pasar un volumen a `t_c` (°C) y P
/// a la base.
pub fn type1m(
    rho_base: f64,
    base_c: f64,
    t_c: f64,
    p: f64,
    p_unit: PressureUnit,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type1M> {
    let (tb_f, t_f) = (c_to_f(base_c), c_to_f(t_c));
    let p_psig = p_unit.to_psig(p.max(0.0));
    check_t_p(t_f, p_psig)?;
    let b = type2(rho_base, tb_f, 0.0, group, alpha60)?;
    let alt = type1(b.rho60, t_f, p_psig, group, alpha60)?;
    let ctl = alt.ctl / b.factors.ctl;
    let ctpl = ctl * alt.cpl;
    Ok(Type1M {
        rho60: b.rho60,
        ctl,
        cpl: alt.cpl,
        ctpl,
        ctpl_rounded: round_increment(ctpl, 1e-5),
        rho_tp: rho_base * ctpl,
        subgroup: alt.subgroup,
    })
}

// ---------- §11.1.6.3 Tipo 3 y §11.1.7.3 Tipo 3M ----------

/// Resultado del Tipo 3: de la condición observada a la alterna pasando por 60 °F.
#[derive(Debug, Clone, PartialEq)]
pub struct Type3 {
    /// Densidad a 60 °F y 0 psig, kg/m³, sin redondear (paso 1).
    pub rho60: f64,
    pub converged: bool,
    /// Factores de la condición observada a la base (paso 1).
    pub observed: Type1,
    /// Factores de la base a la condición alterna (paso 2). Su CTPL lleva un volumen
    /// a la condición alterna a la base.
    pub alternate: Type1,
    /// Densidad a la condición alterna, kg/m³.
    pub rho_tp: f64,
}

/// §11.1.6.3: densidad observada a `to_f` y `po_psig` → densidad y factores a la condición
/// alterna `t_f` y `p_psig`. Usa el ρ60 del paso 1 sin redondear en el paso 2.
pub fn type3(
    rho_obs: f64,
    to_f: f64,
    po_psig: f64,
    t_f: f64,
    p_psig: f64,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type3> {
    let obs = type2(rho_obs, to_f, po_psig, group, alpha60)?;
    let p_psig = p_psig.max(0.0);
    check_t_p(t_f, p_psig)?;
    let alternate = type1(obs.rho60, t_f, p_psig, group, alpha60)?;
    Ok(Type3 {
        rho60: obs.rho60,
        converged: obs.converged,
        rho_tp: alternate.rho_tp,
        observed: obs.factors,
        alternate,
    })
}

/// Resultado del Tipo 3M. Los factores van referidos a la base métrica (15 o 20 °C).
#[derive(Debug, Clone, PartialEq)]
pub struct Type3M {
    pub rho60: f64,
    /// Densidad a la base métrica y 0 kPa, kg/m³.
    pub rho_base: f64,
    pub converged: bool,
    /// De la condición observada a la base métrica.
    pub ctpl_obs: f64,
    pub ctpl_obs_rounded: f64,
    /// De la base métrica a la condición alterna.
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
    pub ctpl_rounded: f64,
    /// Densidad a la condición alterna, kg/m³.
    pub rho_tp: f64,
    pub subgroup: Subgroup,
}

/// §11.1.7.3: densidad observada a `to_c` (°C) y `po` → densidad y factores a la condición
/// alterna `t_c` y `p`, con base `base_c` (15 o 20 °C). Pasos 2 a 5: ρ60 sin redondear,
/// CTL = CTL*/CTL,60 y CTPL = CTL·CPL.
#[allow(clippy::too_many_arguments)]
pub fn type3m(
    rho_obs: f64,
    to_c: f64,
    po: f64,
    t_c: f64,
    p: f64,
    p_unit: PressureUnit,
    base_c: f64,
    group: Group,
    alpha60: Option<f64>,
) -> Result<Type3M> {
    let to_f = c_to_f(to_c);
    let po_psig = p_unit.to_psig(po.max(0.0));
    let t_f = c_to_f(t_c);
    let p_psig = p_unit.to_psig(p.max(0.0));
    let r = type3(rho_obs, to_f, po_psig, t_f, p_psig, group, alpha60)?;
    let ctl60 = type1(r.rho60, c_to_f(base_c), 0.0, group, alpha60)?.ctl;
    let ctpl_obs = r.observed.ctl / ctl60 * r.observed.cpl;
    let ctl = r.alternate.ctl / ctl60;
    let ctpl = ctl * r.alternate.cpl;
    Ok(Type3M {
        rho60: r.rho60,
        rho_base: r.rho60 * ctl60,
        converged: r.converged,
        ctpl_obs,
        ctpl_obs_rounded: round_increment(ctpl_obs, 1e-5),
        ctl,
        cpl: r.alternate.cpl,
        ctpl,
        ctpl_rounded: round_increment(ctpl, 1e-5),
        rho_tp: r.rho_tp,
        subgroup: r.alternate.subgroup,
    })
}
