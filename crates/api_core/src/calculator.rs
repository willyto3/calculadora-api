//! Operaciones de alto nivel que usa la interfaz:
//!
//! 1. [`observed_to_base`]: de una lectura observada (hidrómetro u otra fuente) a la
//!    gravedad API a 60 °F, la densidad relativa 60/60 °F y la densidad a 15 °C y 20 °C.
//! 2. [`volume_correction`]: con la densidad a 60 °F, el VCF (CTL, CPL, CTPL) para pasar
//!    un volumen medido a t y P a la base (60 °F, 15 °C o 20 °C).

use crate::d1298::{self, Base, ReadingUnit};
use crate::mpms11_1::round_increment;
use crate::mpms11_1::{self, Group, OutOfRange, PressureUnit, RangeError, Result, Subgroup};

/// Unidad de temperatura de una entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempUnit {
    F,
    C,
}

impl TempUnit {
    pub fn to_f(self, t: f64) -> f64 {
        match self {
            TempUnit::F => t,
            TempUnit::C => mpms11_1::c_to_f(t),
        }
    }

    pub fn to_c(self, t: f64) -> f64 {
        match self {
            TempUnit::F => mpms11_1::f_to_c(t),
            TempUnit::C => t,
        }
    }
}

/// Qué se leyó y a qué temperatura de referencia está la escala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingKind {
    /// Gravedad API observada (escala a 60 °F).
    Api,
    /// Densidad relativa 60/60 °F observada.
    RelativeDensity,
    /// Densidad observada en kg/m³, escala de referencia 15 °C.
    Density15,
    /// Densidad observada en kg/m³, escala de referencia 20 °C.
    Density20,
}

impl ReadingKind {
    pub const ALL: [ReadingKind; 4] = [
        ReadingKind::Api,
        ReadingKind::RelativeDensity,
        ReadingKind::Density15,
        ReadingKind::Density20,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ReadingKind::Api => "Gravedad API (°API)",
            ReadingKind::RelativeDensity => "Densidad relativa 60/60 °F",
            ReadingKind::Density15 => "Densidad, kg/m³ (referencia 15 °C)",
            ReadingKind::Density20 => "Densidad, kg/m³ (referencia 20 °C)",
        }
    }

    fn unit_and_base(self) -> (ReadingUnit, Base) {
        match self {
            ReadingKind::Api => (ReadingUnit::Api, Base::F60),
            ReadingKind::RelativeDensity => (ReadingUnit::RelativeDensity, Base::F60),
            ReadingKind::Density15 => (ReadingUnit::KgM3, Base::C15),
            ReadingKind::Density20 => (ReadingUnit::KgM3, Base::C20),
        }
    }
}

/// Entrada de la conversión de lectura observada a condiciones base.
/// Diferencia máxima entre la temperatura inicial y la final antes de repetir la medición
/// (ASTM D1298-24 §9, paso 8), en °C.
pub const T_SPREAD_LIMIT_C: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub struct ObservedInput {
    pub kind: ReadingKind,
    pub value: f64,
    /// Temperatura observada antes de leer el hidrómetro (o la única, si no hay final).
    pub t: f64,
    /// Temperatura observada después de leer (D1298 §9, paso 8). Si existe, se usa el
    /// promedio de las dos, ya corregidas por el termómetro (D1298 §10, paso 1).
    pub t_final: Option<f64>,
    pub t_unit: TempUnit,
    pub group: Group,
    /// Corrección de menisco, en la unidad de la lectura (D1298 §9.7, Tabla 1).
    pub meniscus: f64,
    /// Corrección del certificado del hidrómetro, en la unidad de la lectura.
    pub cert_correction: f64,
    /// Corrección del certificado del termómetro, en la unidad de `t_unit`.
    /// Se suma a la temperatura observada antes de todo cálculo (D1298 §10, paso 1).
    pub thermometer_correction: f64,
    /// `true` si la lectura es de hidrómetro de vidrio: aplica el HYC de D1298 §10.
    /// `false` para una densidad observada de otra fuente (sin HYC, solo MPMS 11.1).
    pub glass_hydrometer: bool,
    /// Temperatura de referencia de la escala del hidrómetro, °C, si no es la de la base
    /// (D1298 §10.5, Ec. 10). Solo con hidrómetro de vidrio en kg/m³.
    pub scale_ref: Option<f64>,
}

/// Resultado a condiciones base. Valores sin redondear: redondear solo al mostrar.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseDensities {
    /// Pasos de D1298 §10 (solo con hidrómetro de vidrio).
    pub d1298: Option<d1298::Steps>,
    /// Pasos sin hidrómetro de vidrio (por ejemplo, densímetro digital): sin HYC.
    pub direct: Option<DirectSteps>,
    /// Densidad a 60 °F, kg/m³.
    pub rho60: f64,
    /// Densidad relativa 60/60 °F.
    pub dr60: f64,
    /// Gravedad API.
    pub api60: f64,
    /// Densidad a 15 °C, kg/m³.
    pub rho15: f64,
    /// Densidad a 20 °C, kg/m³.
    pub rho20: f64,
    /// VCF de la condición observada a la base de la escala (5 decimales).
    pub vcf_observed_rounded: f64,
    /// Temperatura usada en el cálculo, ya corregida por el termómetro: °F con base
    /// 60 °F y °C con bases 15 o 20 °C.
    pub t_used: f64,
    /// Diferencia entre la temperatura inicial y la final, en °C (si hay final).
    /// D1298 §9 pide repetir si pasa de 0.05 °C: ver [`T_SPREAD_LIMIT_C`].
    pub t_spread_c: Option<f64>,
    pub base: Base,
    pub subgroup: Subgroup,
    pub converged: bool,
}

/// Pasos intermedios cuando la lectura no es de hidrómetro de vidrio: se corrige la
/// lectura, se pasa a kg/m³ y va directo a MPMS 11.1 (Tipo 2 o 2M), sin la corrección por
/// dilatación del vidrio de D1298 §10.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectSteps {
    /// Lectura + menisco + certificado, en la unidad de la lectura.
    pub corrected_reading: f64,
    /// Densidad observada, kg/m³ (D1298-24 Ec. 2 o 3; igual a la lectura si ya es kg/m³).
    pub rho_obs: f64,
}

/// Lectura observada → condiciones base (D1298 §10 + MPMS 11.1 §11.1.6.2 / §11.1.7.2).
pub fn observed_to_base(input: &ObservedInput) -> Result<BaseDensities> {
    if !input.value.is_finite() || !input.t.is_finite() || !input.thermometer_correction.is_finite()
    {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let (unit, base) = input.kind.unit_and_base();
    // La temperatura va en °F para base 60 °F y en °C para bases métricas (D1298 §10).
    if input.t_final.is_some_and(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    // Primero la corrección del termómetro, en la unidad en que se leyó, luego el promedio
    // de las dos temperaturas y su registro a 0.1 (ASTM D1298-24 §10, paso 1).
    // Supuestos (la norma da el 0.1 en °C y no dice cómo redondear una mitad):
    // - el promedio se redondea a 0.1 en la unidad en que se leyó (0.1 °C o 0.1 °F; 0.1 °F
    //   es el incremento de MPMS 11.1-2004 §11.1.5.4);
    // - una mitad exacta va al par, como en MPMS 11.1-2004 §11.1.5.4 (25.05 → 25.0);
    // - una sola temperatura se usa tal cual, sin redondear.
    let t1 = input.t + input.thermometer_correction;
    let (t_read, t_spread_c) = match input.t_final {
        Some(t2) => {
            let t2 = t2 + input.thermometer_correction;
            let spread = (input.t_unit.to_c(t2) - input.t_unit.to_c(t1)).abs();
            (round_increment((t1 + t2) / 2.0, 0.1), Some(spread))
        }
        None => (t1, None),
    };
    let t = match base {
        Base::F60 => input.t_unit.to_f(t_read),
        Base::C15 | Base::C20 => input.t_unit.to_c(t_read),
    };
    let mut direct = None;
    let (steps, rho60, vcf, subgroup, converged) = if input.glass_hydrometer {
        let s = d1298::calculate(&d1298::Input {
            reading: input.value,
            unit,
            t,
            base,
            meniscus: input.meniscus,
            cert_correction: input.cert_correction,
            group: input.group,
            scale_ref: input.scale_ref,
        })?;
        let (r, v, sg, c) = (s.rho60, s.vcf_rounded, s.subgroup, s.converged);
        (Some(s), r, v, sg, c)
    } else {
        if input.scale_ref.is_some() {
            // Ec. 10 es de la escala de un hidrómetro de vidrio.
            return Err(OutOfRange(RangeError::InvalidReading));
        }
        let lect = input.value + input.meniscus + input.cert_correction;
        let rho_obs = match unit {
            ReadingUnit::Api => d1298::api_to_kgm3(lect),
            ReadingUnit::RelativeDensity => d1298::dr_to_kgm3(lect),
            ReadingUnit::KgM3 => lect,
        };
        direct = Some(DirectSteps {
            corrected_reading: lect,
            rho_obs,
        });
        match base.celsius() {
            None => {
                let r = mpms11_1::type2(rho_obs, t, 0.0, input.group, None)?;
                (
                    None,
                    r.rho60,
                    r.factors.ctpl_rounded,
                    r.factors.subgroup,
                    r.converged,
                )
            }
            Some(bc) => {
                let r =
                    mpms11_1::type2m(rho_obs, t, bc, 0.0, PressureUnit::Kpa, input.group, None)?;
                (None, r.rho60, r.ctpl_rounded, r.subgroup, r.converged)
            }
        }
    };
    // ρ15 = ρ60·CTL(59 °F) y ρ20 = ρ60·CTL(68 °F) (§11.1.3.6).
    let rho15 = rho60 * mpms11_1::type1(rho60, 59.0, 0.0, input.group, None)?.ctl;
    let rho20 = rho60 * mpms11_1::type1(rho60, 68.0, 0.0, input.group, None)?.ctl;
    Ok(BaseDensities {
        d1298: steps,
        direct,
        rho60,
        dr60: mpms11_1::kgm3_to_dr(rho60),
        api60: mpms11_1::kgm3_to_api(rho60),
        rho15,
        rho20,
        vcf_observed_rounded: vcf,
        t_used: t,
        t_spread_c,
        base,
        subgroup,
        converged,
    })
}

/// Densidad a la base con la que se entra al VCF: las de MPMS 11.1-2004 §11.1.6.1 (Tipo 1,
/// a 60 °F: °API, densidad relativa 60/60 °F o kg/m³) y §11.1.7.1 (Tipo 1M, kg/m³ a 15 o
/// 20 °C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseKind {
    Api60,
    Rd60,
    D60,
    D15,
    D20,
}

/// ρ60 a partir de una densidad base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rho60 {
    /// Densidad a 60 °F, kg/m³.
    pub rho60: f64,
    /// `false` si el paso de 15/20 °C a 60 °F no cumplió el criterio de §11.1.6.2.
    pub converged: bool,
}

/// Lleva una densidad base a ρ60. °API y densidad relativa se convierten directo
/// (§11.1.5.1). Una densidad a 15 o 20 °C se pasa a 60 °F como en §11.1.7.1: los cálculos
/// métricos pasan por 60 °F, con el Tipo 2 a la temperatura de la base y 0 psig.
pub fn rho60_from_base(kind: BaseKind, x: f64, group: Group) -> Result<Rho60> {
    if !x.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let direct = |rho60: f64| {
        Ok(Rho60 {
            rho60,
            converged: true,
        })
    };
    match kind {
        BaseKind::Api60 if x <= -131.5 => Err(OutOfRange(RangeError::InvalidReading)),
        BaseKind::Api60 => direct(mpms11_1::api_to_kgm3(x)),
        BaseKind::Rd60 => direct(mpms11_1::dr_to_kgm3(x)),
        BaseKind::D60 => direct(x),
        BaseKind::D15 | BaseKind::D20 => {
            let bc = if kind == BaseKind::D15 { 15.0 } else { 20.0 };
            let r = mpms11_1::type2(x, mpms11_1::c_to_f(bc), 0.0, group, None)?;
            Ok(Rho60 {
                rho60: r.rho60,
                converged: r.converged,
            })
        }
    }
}

/// Entrada del VCF a condiciones de tanque o línea.
#[derive(Debug, Clone, PartialEq)]
pub struct VcfInput {
    /// Densidad a 60 °F, kg/m³.
    pub rho60: f64,
    pub group: Group,
    /// Temperatura del líquido.
    pub t: f64,
    pub t_unit: TempUnit,
    /// Presión manométrica.
    pub p: f64,
    pub p_unit: PressureUnit,
    /// Base a la que se lleva el volumen.
    pub base: Base,
}

/// VCF de t y P a la base.
#[derive(Debug, Clone, PartialEq)]
pub struct Vcf {
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
    /// CTPL redondeado a 5 decimales (§11.1.5.4), el valor que se reporta.
    pub ctpl_rounded: f64,
    /// Fp en 10⁻⁵/psi.
    pub fp_psi: f64,
    pub subgroup: Subgroup,
    /// Densidad a t y P, kg/m³: ρ60 · CTPL de 60 °F a t y P, sin redondear (§11.1.6.1 paso 9).
    pub rho_tp: f64,
    /// Temperatura en °F y presión en psig con que se calculó.
    pub t_f: f64,
    pub p_psig: f64,
    /// Intermedios de 60 °F a t y P (§11.1.6.1 pasos 2 a 8): t*, ρ*, α60, CTL*, Fp, CPL y CTPL*.
    pub alt: mpms11_1::Type1,
    /// Con base métrica, CTL de 60 °F a la base (§11.1.7.1 paso 2, «Ctl,60»).
    pub ctl_base: Option<f64>,
}

/// Volumen medido a t y P llevado a la base: V · CTPL (§11.1.6.1 y §11.1.7.1, paso 9; §11.1.6.3
/// y §11.1.7.3, paso 3). Con la Adenda 2 (2019) se usa el CTPL sin redondear; el redondeado a 5
/// decimales es el que se reporta. Volumen vacío, negativo o no finito: error.
pub fn volume_at_base(volume: f64, ctpl: f64) -> Result<f64> {
    if !volume.is_finite() || !ctpl.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if volume < 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    Ok(volume * ctpl)
}

/// Volumen a la base llevado a otra condición: V base / CTPL (CTPL sin redondear, Adenda 2).
pub fn volume_from_base(volume_base: f64, ctpl: f64) -> Result<f64> {
    if !volume_base.is_finite() || !ctpl.is_finite() || ctpl == 0.0 {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if volume_base < 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    Ok(volume_base / ctpl)
}

/// VCF con MPMS 11.1-2004: Tipo 1 (§11.1.6.1) para 60 °F; para 15/20 °C, el CTL a la base
/// métrica es CTL(t)/CTL(base) como en el Tipo 1M (§11.1.7.1), partiendo de ρ60 ya conocida.
pub fn volume_correction(input: &VcfInput) -> Result<Vcf> {
    if !input.t.is_finite() || !input.p.is_finite() || !input.rho60.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let t_f = input.t_unit.to_f(input.t);
    let p_psig = input.p_unit.to_psig(input.p.max(0.0));
    mpms11_1::check_t_p(t_f, p_psig)?;
    let alt = mpms11_1::type1(input.rho60, t_f, p_psig, input.group, None)?;
    let ctl_base = match input.base.celsius() {
        None => None,
        Some(bc) => {
            Some(mpms11_1::type1(input.rho60, mpms11_1::c_to_f(bc), 0.0, input.group, None)?.ctl)
        }
    };
    let ctl = alt.ctl / ctl_base.unwrap_or(1.0);
    let ctpl = ctl * alt.cpl;
    Ok(Vcf {
        ctl,
        cpl: alt.cpl,
        ctpl,
        ctpl_rounded: mpms11_1::round_increment(ctpl, 1e-5),
        fp_psi: alt.fp_psi,
        subgroup: alt.subgroup,
        rho_tp: alt.rho_tp,
        t_f,
        p_psig,
        alt,
        ctl_base,
    })
}

/// Densidad medida por densímetro (en línea o digital de laboratorio) a su temperatura y
/// presión, para llevarla a la base con MPMS 11.1-2004: Tipo 2 a 60 °F (§11.1.6.2) o Tipo 2M
/// a 15 o 20 °C (§11.1.7.2). No lleva corrección de vidrio: no es un hidrómetro (D4052 §13).
#[derive(Debug, Clone, PartialEq)]
pub struct LineInput {
    pub value: f64,
    /// Unidad de la medición: °API, densidad relativa o kg/m³ (§11.1.5.1).
    pub unit: ReadingUnit,
    pub t: f64,
    pub t_unit: TempUnit,
    /// Presión manométrica; negativa cuenta como 0 (§11.1.6.2, ejemplos con −5 kPa).
    pub p: f64,
    pub p_unit: PressureUnit,
    pub group: Group,
    pub base: Base,
    /// Condición del medidor (alterna), opcional: temperatura y presión manométrica en las
    /// mismas unidades de la medición. Con ella se calcula el Tipo 3 (§11.1.6.3) o el 3M
    /// (§11.1.7.3).
    pub meter: Option<MeterCondition>,
}

/// Temperatura y presión manométrica del medidor, en las unidades de [`LineInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeterCondition {
    pub t: f64,
    pub p: f64,
}

/// Densidad y factores en la condición del medidor. El CTPL lleva un volumen medido en el
/// medidor a la base elegida. Valores sin redondear salvo `ctpl_rounded`.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterResult {
    pub t_f: f64,
    pub p_psig: f64,
    /// Intermedios de 60 °F al medidor (Tipo 1 con el ρ60 sin redondear).
    pub alt: mpms11_1::Type1,
    /// Densidad en el medidor, kg/m³.
    pub rho: f64,
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
    pub ctpl_rounded: f64,
}

/// Resultado de una densidad medida llevada a la base. Valores sin redondear.
#[derive(Debug, Clone, PartialEq)]
pub struct LineResult {
    /// Densidad medida en kg/m³.
    pub rho_obs: f64,
    /// Temperatura en °F y presión en psig con que se calculó.
    pub t_f: f64,
    pub p_psig: f64,
    pub rho60: f64,
    /// Densidad a la base pedida (igual a ρ60 con base 60 °F).
    pub rho_base: f64,
    pub base: Base,
    pub rho15: f64,
    pub rho20: f64,
    pub api60: f64,
    pub dr60: f64,
    /// Factores de la condición medida a la base.
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
    pub ctpl_rounded: f64,
    pub subgroup: Subgroup,
    pub converged: bool,
    /// Condición del medidor, si se dio.
    pub meter: Option<MeterResult>,
    /// Intermedios de la condición medida a 60 °F con el ρ60 final (§11.1.6.2): t*, ρ*,
    /// α60, CTL*, Fp, CPL y CTPL*.
    pub observed: mpms11_1::Type1,
    /// Iteraciones de §11.1.6.2 hasta converger.
    pub iterations: u32,
    /// Con base métrica, CTL de 60 °F a la base (§11.1.7.2 paso 3, «Ctl,60»).
    pub ctl_base: Option<f64>,
}

/// Densidad medida a t y P → condiciones base (MPMS 11.1-2004 §11.1.6.2 y §11.1.7.2) y, si
/// se da la condición del medidor, a esa condición (§11.1.6.3 y §11.1.7.3).
pub fn line_to_base(input: &LineInput) -> Result<LineResult> {
    if !input.value.is_finite() || !input.t.is_finite() || !input.p.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let rho_obs = match input.unit {
        ReadingUnit::Api if input.value <= -131.5 => {
            return Err(OutOfRange(RangeError::InvalidReading));
        }
        ReadingUnit::Api => mpms11_1::api_to_kgm3(input.value),
        ReadingUnit::RelativeDensity => mpms11_1::dr_to_kgm3(input.value),
        ReadingUnit::KgM3 => input.value,
    };
    let g = input.group;
    let t_f = input.t_unit.to_f(input.t);
    let p_psig = input.p_unit.to_psig(input.p.max(0.0));
    let (rho60, rho_base, ctl, cpl, ctpl, ctpl_rounded, subgroup, converged) =
        match input.base.celsius() {
            None => {
                let r = mpms11_1::type2(rho_obs, t_f, p_psig, g, None)?;
                let f = r.factors;
                (
                    r.rho60,
                    r.rho60,
                    f.ctl,
                    f.cpl,
                    f.ctpl,
                    f.ctpl_rounded,
                    f.subgroup,
                    r.converged,
                )
            }
            Some(bc) => {
                let r = mpms11_1::type2m(
                    rho_obs,
                    input.t_unit.to_c(input.t),
                    bc,
                    input.p,
                    input.p_unit,
                    g,
                    None,
                )?;
                (
                    r.rho60,
                    r.rho_base,
                    r.ctl,
                    r.cpl,
                    r.ctpl,
                    r.ctpl_rounded,
                    r.subgroup,
                    r.converged,
                )
            }
        };
    let meter = match input.meter {
        None => None,
        Some(mc) => {
            if !mc.t.is_finite() || !mc.p.is_finite() {
                return Err(OutOfRange(RangeError::MissingValue));
            }
            let mt_f = input.t_unit.to_f(mc.t);
            let mp_psig = input.p_unit.to_psig(mc.p.max(0.0));
            Some(match input.base.celsius() {
                None => {
                    let r = mpms11_1::type3(rho_obs, t_f, p_psig, mt_f, mp_psig, g, None)?;
                    let a = r.alternate;
                    MeterResult {
                        t_f: mt_f,
                        p_psig: mp_psig,
                        alt: a.clone(),
                        rho: r.rho_tp,
                        ctl: a.ctl,
                        cpl: a.cpl,
                        ctpl: a.ctpl,
                        ctpl_rounded: a.ctpl_rounded,
                    }
                }
                Some(bc) => {
                    let r = mpms11_1::type3m(
                        rho_obs,
                        input.t_unit.to_c(input.t),
                        input.p,
                        input.t_unit.to_c(mc.t),
                        mc.p,
                        input.p_unit,
                        bc,
                        g,
                        None,
                    )?;
                    MeterResult {
                        t_f: mt_f,
                        p_psig: mp_psig,
                        alt: mpms11_1::type1(r.rho60, mt_f, mp_psig, g, None)?,
                        rho: r.rho_tp,
                        ctl: r.ctl,
                        cpl: r.cpl,
                        ctpl: r.ctpl,
                        ctpl_rounded: r.ctpl_rounded,
                    }
                }
            })
        }
    };
    // Intermedios para «Pasos del cálculo»: el Tipo 2 a la condición medida (en métrico es el
    // mismo paso 2 de §11.1.7.2) y el CTL de 60 °F a la base métrica.
    let obs = mpms11_1::type2(rho_obs, t_f, p_psig, g, None)?;
    let ctl_base = match input.base.celsius() {
        None => None,
        Some(bc) => Some(mpms11_1::type1(rho60, mpms11_1::c_to_f(bc), 0.0, g, None)?.ctl),
    };
    // ρ15 = ρ60·CTL(59 °F) y ρ20 = ρ60·CTL(68 °F) (§11.1.3.6).
    let rho15 = rho60 * mpms11_1::type1(rho60, 59.0, 0.0, g, None)?.ctl;
    let rho20 = rho60 * mpms11_1::type1(rho60, 68.0, 0.0, g, None)?.ctl;
    Ok(LineResult {
        rho_obs,
        t_f,
        p_psig,
        rho60,
        rho_base,
        base: input.base,
        rho15,
        rho20,
        api60: mpms11_1::kgm3_to_api(rho60),
        dr60: mpms11_1::kgm3_to_dr(rho60),
        ctl,
        cpl,
        ctpl,
        ctpl_rounded,
        subgroup,
        converged,
        meter,
        observed: obs.factors,
        iterations: obs.iterations,
        ctl_base,
    })
}

/// Redondeo de reporte: 0.1 °API, 0.0001 DR, 0.1 kg/m³ (D1298 §11, MPMS 11.1 §11.1.5.4).
pub mod report {
    use crate::mpms11_1::round_increment;

    pub fn api(x: f64) -> f64 {
        round_increment(x, 0.1)
    }

    pub fn dr(x: f64) -> f64 {
        round_increment(x, 0.0001)
    }

    pub fn kgm3(x: f64) -> f64 {
        round_increment(x, 0.1)
    }

    pub fn factor(x: f64) -> f64 {
        round_increment(x, 0.00001)
    }
}

impl crate::norm::Cited for Vcf {
    fn cite(&self) -> crate::norm::Cite {
        // Con base métrica, ctl_base viene del paso 2 de §11.1.7.1 (Tipo 1M).
        crate::norm::Norm::Mpms11_1.at(if self.ctl_base.is_some() {
            "§11.1.7.1"
        } else {
            "§11.1.6.1"
        })
    }
}

impl crate::norm::Cited for LineResult {
    fn cite(&self) -> crate::norm::Cite {
        let s = match (self.base.celsius().is_some(), self.meter.is_some()) {
            (false, false) => "§11.1.6.2",
            (true, false) => "§11.1.7.2",
            (false, true) => "§11.1.6.3",
            (true, true) => "§11.1.7.3",
        };
        crate::norm::Norm::Mpms11_1.at(s)
    }
}

impl crate::norm::Cited for BaseDensities {
    fn cite(&self) -> crate::norm::Cite {
        if self.d1298.is_some() {
            crate::norm::Norm::D1298.at("§10")
        } else if self.base == Base::F60 {
            crate::norm::Norm::Mpms11_1.at("§11.1.6.2")
        } else {
            crate::norm::Norm::Mpms11_1.at("§11.1.7.2")
        }
    }
}
