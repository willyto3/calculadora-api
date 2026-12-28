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
//!
//! Con factor compuesto (CMF, §9.6.4) el CPL del tiquete es 1; con un medidor compensado por
//! temperatura o presión, el CTL o el CPL que ya trae el pulso se ponen en 1 (§9.2.5).
//!
//! Prueba del medidor (§9.5, §10.5 y §12): por corrida, GSVp = BPV · CTSp · CPSp · CTLp · CPLp
//! (Ec. 14 a 16) e ISVm = IVm · CTLm · CPLm (Ec. 11), con IVm = pulsos / NKF (Ec. 9); IMF =
//! GSVp / ISVm (Ec. 19). Con el método de datos promedio se hace lo mismo con los promedios de
//! las corridas (Ec. 23) y da el MF directo (Ec. 24). Factores a 6 decimales, volúmenes de prueba a 7
//! cifras significativas, IMF a 6 decimales y MF a 4 (Tablas 7 y 8).

use crate::calculator::{
    self, BaseKind, LineInput, ObservedInput, ReadingKind, TempUnit, VcfInput,
};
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
    /// Densidad observada en kg/m³ (densímetro, ya con su factor DMF, o hidrómetro ya corregido
    /// por el vidrio) a su temperatura y presión manométrica, en las unidades del tiquete. Se
    /// lleva a la base con MPMS 11.1 Tipo 2 o 2M (§9.2.1).
    Observed { value: f64, t: f64, p: f64 },
    /// Lectura de hidrómetro de vidrio a su temperatura (°API con 60 °F; kg/m³ con base
    /// métrica): pasa por ASTM D1298 §10, con el HYC, a la base (§9.2.1).
    Hydrometer { value: f64, t: f64 },
}

/// Factor del medidor del tiquete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FactorKind {
    /// Factor del medidor (MF).
    #[default]
    Mf,
    /// Factor compuesto (CMF = MF · CPL de operación, §9.6.4): el CPL del tiquete es 1.
    Cmf,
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
    /// MF o CMF.
    pub factor: FactorKind,
    /// Medidor compensado por temperatura: el CTL del tiquete es 1 (§9.2.5).
    pub temp_compensated: bool,
    /// Medidor compensado por presión: el CPL del tiquete es 1 (§9.2.5).
    pub press_compensated: bool,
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

fn base_temp(base: Base) -> f64 {
    match base {
        Base::F60 => 60.0,
        Base::C15 => 15.0,
        Base::C20 => 20.0,
    }
}

impl TicketInput {
    /// El CTL del tiquete va en 1: medidor compensado por temperatura (§9.2.5).
    pub fn ctl_is_one(&self) -> bool {
        self.temp_compensated
    }

    /// El CPL del tiquete va en 1: compensado por presión (§9.2.5) o CMF (§9.6.4).
    pub fn cpl_is_one(&self) -> bool {
        self.press_compensated || self.factor == FactorKind::Cmf
    }

    fn base_temp(&self) -> f64 {
        base_temp(self.base)
    }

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
        TicketDensity::Hydrometer { value, t } => {
            let kind = match input.base {
                Base::F60 => ReadingKind::Api,
                Base::C15 => ReadingKind::Density15,
                Base::C20 => ReadingKind::Density20,
            };
            let r = calculator::observed_to_base(&ObservedInput {
                kind,
                value,
                t,
                t_final: None,
                t_unit,
                group: input.group,
                meniscus: 0.0,
                cert_correction: 0.0,
                thermometer_correction: 0.0,
                glass_hydrometer: true,
                scale_ref: None,
            })?;
            let base = match input.base {
                Base::F60 => r.rho60,
                Base::C15 => r.rho15,
                Base::C20 => r.rho20,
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
    // §9.2: CTL y CPL de MPMS 11.1 por separado, de las condiciones del medidor a la base. Lo que
    // va en 1 no usa su temperatura o su presión («N/A» en el ejemplo D.4): no limita el cálculo.
    let (one_ctl, one_cpl) = (input.ctl_is_one(), input.cpl_is_one());
    let vcf = calculator::volume_correction(&VcfInput {
        rho60,
        group: input.group,
        t: if one_ctl && one_cpl {
            input.base_temp()
        } else {
            input.t
        },
        t_unit,
        p: if one_cpl { 0.0 } else { input.p },
        p_unit: input.p_unit,
        base: input.base,
    })?;
    let ctl_raw = if one_ctl { 1.0 } else { vcf.ctl };
    let cpl_raw = if one_cpl { 1.0 } else { vcf.cpl };
    let ctl = round_half_up(ctl_raw, 1e-6);
    let cpl = round_half_up(cpl_raw, 1e-6);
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
        ctl_raw,
        cpl,
        cpl_raw,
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

/// Acero del probador (§9.5; valores por defecto en las Tablas 5 y 6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProverSteel {
    /// Coeficiente lineal del tubo, por grado de la base (1/°F con 60 °F, 1/°C con métrica).
    pub gl_p: f64,
    /// Desplazador cautivo con detectores externos: coeficiente lineal de la varilla de los
    /// detectores (Ec. 5). `None`: detectores internos o probador de tanque (Ec. 4).
    pub gl_d: Option<f64>,
    /// Diámetro exterior y espesor de pared, en las mismas unidades (Ec. 6 y 7).
    pub od: f64,
    pub wt: f64,
    /// Módulo de elasticidad, en la unidad de presión de la prueba.
    pub e: f64,
    /// Probador de doble pared o tanque atmosférico: CPSp = 1.
    pub no_pressure: bool,
}

/// Una corrida de la prueba (o los promedios, con el método de datos promedio).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProverRun {
    /// Volumen base del probador (o BPVa = SRu − SRl del tanque, Ec. 16).
    pub bpv: f64,
    /// Pulsos del medidor en la corrida.
    pub pulses: f64,
    /// Temperatura y presión manométrica en el probador y en el medidor.
    pub tp: f64,
    pub pp: f64,
    pub tm: f64,
    pub pm: f64,
    /// Temperatura de la varilla de los detectores (Ec. 5).
    pub td: Option<f64>,
    /// Densidad a 60 °F, kg/m³.
    pub rho60: f64,
}

/// Medidor maestro usado como patrón (§12.2.2 y §12.6.4): GSVmm = (pulsos / NKFmm) · MMF · CTLmm · CPLmm,
/// con la temperatura y presión del maestro en `ProverRun::tp` y `pp`; el acero no entra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterMeter {
    pub pulses: f64,
    pub nkf: f64,
    pub mmf: f64,
}

/// Datos de una prueba de medidor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProveInput {
    pub base: Base,
    pub group: Group,
    pub p_unit: PressureUnit,
    /// Factor K nominal (pulsos por unidad de volumen indicado).
    pub nkf: f64,
    pub steel: ProverSteel,
    pub run: ProverRun,
    /// Con medidor maestro, en lugar del probador.
    pub master: Option<MasterMeter>,
}

/// Resultado de una corrida, con los redondeos de las Tablas 7 y 8.
#[derive(Debug, Clone, PartialEq)]
pub struct ProveResult {
    pub ctsp: f64,
    pub cpsp: f64,
    pub ctlp: f64,
    pub cplp: f64,
    pub gsvp: f64,
    pub ivm: f64,
    pub ctlm: f64,
    pub cplm: f64,
    pub isvm: f64,
    /// GSVp / ISVm a 6 decimales (IMF de la corrida, Ec. 19).
    pub imf: f64,
    /// GSVp / ISVm a 4 decimales: el MF con el método de datos promedio (Ec. 24).
    pub mf: f64,
    /// Cada valor antes de su propio redondeo (con los factores anteriores ya redondeados,
    /// como manda la cadena de la Tabla 8).
    pub raw: ProveRaw,
}

/// Valores sin redondear de una corrida, para la columna «Sin redondear».
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProveRaw {
    pub ctsp: f64,
    pub cpsp: f64,
    pub ctlp: f64,
    pub cplp: f64,
    pub gsvp: f64,
    pub ivm: f64,
    pub ctlm: f64,
    pub cplm: f64,
    pub isvm: f64,
    pub imf: f64,
}

/// Siete cifras significativas, la mitad hacia arriba (volúmenes de prueba, Tabla 8).
pub fn sig7(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let mag = x.abs().log10().floor() as i32;
    round_half_up(x, 10f64.powi(mag - 6))
}

/// CTSp (Ec. 4 o 5) sin redondear.
pub fn cts(steel: &ProverSteel, tp: f64, td: Option<f64>, tb: f64) -> f64 {
    let wall = 1.0 + steel.gl_p * (tp - tb);
    match (steel.gl_d, td) {
        (Some(gld), Some(td)) => wall * wall * (1.0 + gld * (td - tb)),
        _ => wall.powi(3),
    }
}

/// CPSp (Ec. 6 y 7) sin redondear, con ID = OD − 2·WT y la presión base 0 manométrica. Una presión
/// negativa cuenta como 0, igual que en el CPL (MPMS 11.1 §11.1.6.2).
/// `prove_run` rechaza OD ≤ 2·WT (pared más gruesa que el tubo, p. ej. con OD y WT invertidos).
pub fn cps(steel: &ProverSteel, pp: f64) -> f64 {
    if steel.no_pressure {
        return 1.0;
    }
    let id = steel.od - 2.0 * steel.wt;
    1.0 + id * pp.max(0.0) / (steel.e * steel.wt)
}

/// Una corrida de la prueba (§10.5 y §12.2).
pub fn prove_run(input: &ProveInput) -> Result<ProveResult> {
    let s = &input.steel;
    let r = &input.run;
    let all = [
        input.nkf, s.gl_p, s.od, s.wt, s.e, r.bpv, r.pulses, r.tp, r.pp, r.tm, r.pm, r.rho60,
    ];
    if all.iter().any(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let prover = input.master.is_none();
    if input.nkf <= 0.0
        || r.pulses <= 0.0
        || (prover
            && (r.bpv <= 0.0
                || (!s.no_pressure && (s.e <= 0.0 || s.wt <= 0.0 || s.od <= 2.0 * s.wt))))
    {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let t_unit = match input.base {
        Base::F60 => TempUnit::F,
        _ => TempUnit::C,
    };
    let tb = base_temp(input.base);
    let liquid = |t: f64, p: f64| {
        calculator::volume_correction(&VcfInput {
            rho60: r.rho60,
            group: input.group,
            t,
            t_unit,
            p,
            p_unit: input.p_unit,
            base: input.base,
        })
    };
    let f6 = |x: f64| round_half_up(x, 1e-6);
    let lp = liquid(r.tp, r.pp)?;
    let lm = liquid(r.tm, r.pm)?;
    let (ctlp, cplp) = (f6(lp.ctl), f6(lp.cpl));
    let (ctlm, cplm) = (f6(lm.ctl), f6(lm.cpl));
    let (ctsp_raw, cpsp_raw, gsvp_raw) = match input.master {
        Some(mm) => {
            if !(mm.pulses > 0.0 && mm.nkf > 0.0 && mm.mmf > 0.0) {
                return Err(OutOfRange(RangeError::InvalidReading));
            }
            let ivmm = sig7(mm.pulses / mm.nkf);
            let mmf = round_half_up(mm.mmf, 1e-4);
            (1.0, 1.0, ivmm * mmf * ctlp * cplp)
        }
        None => {
            let (a, b) = (cts(s, r.tp, r.td, tb), cps(s, r.pp));
            (a, b, r.bpv * f6(a) * f6(b) * ctlp * cplp)
        }
    };
    let (ctsp, cpsp, gsvp) = (f6(ctsp_raw), f6(cpsp_raw), sig7(gsvp_raw));
    let ivm_raw = r.pulses / input.nkf;
    let ivm = sig7(ivm_raw);
    let isvm_raw = ivm * ctlm * cplm;
    let isvm = sig7(isvm_raw);
    let raw = ProveRaw {
        ctsp: ctsp_raw,
        cpsp: cpsp_raw,
        ctlp: lp.ctl,
        cplp: lp.cpl,
        gsvp: gsvp_raw,
        ivm: ivm_raw,
        ctlm: lm.ctl,
        cplm: lm.cpl,
        isvm: isvm_raw,
        imf: gsvp / isvm,
    };
    Ok(ProveResult {
        raw,
        ctsp,
        cpsp,
        ctlp,
        cplp,
        gsvp,
        ivm,
        ctlm,
        cplm,
        isvm,
        imf: f6(gsvp / isvm),
        mf: round_half_up(gsvp / isvm, 1e-4),
    })
}

/// Factor compuesto CMF = MF · CPL a la presión normal de operación (§9.6.4), a 4 decimales.
pub fn composite_factor(mf: f64, cpl_normal: f64) -> f64 {
    round_half_up(round_half_up(mf, 1e-4) * cpl_normal, 1e-4)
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
