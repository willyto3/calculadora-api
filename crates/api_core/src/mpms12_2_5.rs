//! API MPMS 12.2.5 (2001, R2016): volumen base de un probador con un medidor maestro, en unidades
//! USC (bbl, °F, psig).
//!
//! 1. El medidor maestro se prueba contra el probador maestro antes y después de las corridas
//!    (§12.1.1, factor de cada corrida, o §12.1.2, promedio de los datos): MMF inicial y final.
//! 2. Con el promedio de los dos se calcula el volumen de cada pasada del probador de campo
//!    (§12.1.3 y §12.1.4): Vb = ISVmm / CCFp. En un bidireccional, ida y vuelta suman.
//! 3. El BPV es el promedio de tres o más juegos a caudales distintos (§9.1, §9.2 y §12.1.4).
//!
//! Factores a 6 decimales (Tabla 8) y volúmenes según su tamaño (Tabla 9). CTL y CPL de los
//! hidrocarburos salen de MPMS 11.1-2004; los ejemplos de la norma, de 2001, usan las tablas de
//! 1980, que difieren a lo sumo en la sexta cifra. Para el agua, CTDW de MPMS 11.4.1 y la
//! compresibilidad de MPMS 12.2.4.

use crate::calculator::{self, TempUnit, VcfInput};
use crate::d1298::Base;
use crate::mpms11_1::{Group, OutOfRange, PressureUnit, RangeError, Result};
use crate::norm::{Cite, Cited, Norm};
use crate::{mpms11_4_1, mpms12_2_4};

const N: Norm = Norm::Mpms12_2_5;

/// Rango máximo (%) entre corridas, entre el MMF inicial y el final y entre juegos (§9).
pub const RANGE_LIMIT: f64 = 0.020;
/// Corridas seguidas para un MMF: mínimo y máximo (§9.1 y §9.2).
pub const MMF_RUNS: (usize, usize) = (5, 10);
/// Corridas seguidas del probador de campo: mínimo y máximo.
pub const FIELD_RUNS: (usize, usize) = (3, 6);
/// Juegos a caudales distintos para el BPV, y cambio mínimo de caudal entre ellos (%).
pub const SETS: usize = 3;
pub const FLOW_CHANGE: f64 = 25.0;

const TB: f64 = 60.0;

fn f6(x: f64) -> f64 {
    N.round(x, 1e-6)
}

/// Decimales de un volumen en barriles (Tabla 9).
pub fn volume_decimals(x: f64) -> usize {
    match x.abs() {
        x if x < 1.0 => 6,
        x if x < 10.0 => 5,
        _ => 4,
    }
}

/// Un volumen en barriles, redondeado como pide la Tabla 9.
pub fn round_volume(x: f64) -> f64 {
    N.round(x, 10f64.powi(-(volume_decimals(x) as i32)))
}

/// El líquido de la calibración.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Liquid {
    /// Hidrocarburo, con su densidad a 60 °F en kg/m³.
    Hydrocarbon {
        group: Group,
        rho60: f64,
    },
    Water,
}

/// Dilatación del acero del probador (§10.2.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Expansion {
    /// Coeficiente cúbico, 1/°F: detectores en el tubo, o tanque.
    Cubical(f64),
    /// Detectores externos, en una varilla: coeficiente de área del tubo y lineal de la varilla.
    External { area: f64, linear: f64 },
}

/// Pared del probador, para el efecto de la presión (§10.2.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wall {
    /// Diámetro interior y espesor, in, y módulo de elasticidad, psi.
    Single { id: f64, wt: f64, e: f64 },
    /// Doble pared o tanque abierto: CPS = 1.
    Balanced,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steel {
    pub expansion: Expansion,
    pub wall: Wall,
}

/// Temperatura y presión del líquido, °F y psig.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    pub t: f64,
    pub p: f64,
}

/// Factores de un probador.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProverFactors {
    pub cts: f64,
    pub cps: f64,
    pub ctl: f64,
    pub cpl: f64,
    pub ccf: f64,
}

/// Factores del medidor maestro. Con agua, `ctl` es el CTDW respecto al probador.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeterFactors {
    pub ctl: f64,
    pub cpl: f64,
    /// MMF · CTL · CPL; al probar el maestro, el MMF es 1.
    pub ccf: f64,
}

fn invalid() -> OutOfRange {
    OutOfRange(RangeError::InvalidReading)
}

fn hydrocarbon(group: Group, rho60: f64, s: State) -> Result<(f64, f64)> {
    let v = calculator::volume_correction(&VcfInput {
        rho60,
        group,
        t: s.t,
        t_unit: TempUnit::F,
        p: s.p,
        p_unit: PressureUnit::Psig,
        base: Base::F60,
    })?;
    Ok((f6(v.ctl), f6(v.cpl)))
}

/// CTDW: agua en el medidor sobre agua en el probador, a 6 decimales (MPMS 11.4.1 Ec. 12). Las
/// temperaturas van sin el escalón de 0,05 °C de esa norma: aquí difieren en décimas de °F y el
/// escalón pesa tanto como la corrección. Así salen los ejemplos.
fn water_ratio(t_prover: f64, t_meter: f64) -> f64 {
    let rho = |t: f64| mpms11_4_1::density((t - 32.0) / 1.8);
    f6(rho(t_meter) / rho(t_prover))
}

/// CTS del probador (§10.2.2), a 6 decimales. `td`: temperatura de la varilla.
pub fn cts(e: Expansion, tp: f64, td: Option<f64>) -> f64 {
    f6(match e {
        Expansion::Cubical(g) => 1.0 + (tp - TB) * g,
        Expansion::External { area, linear } => {
            (1.0 + (tp - TB) * area) * (1.0 + (td.unwrap_or(tp) - TB) * linear)
        }
    })
}

/// Factores de un probador (§12.1.1, paso 12A).
pub fn prover_factors(
    liquid: Liquid,
    steel: &Steel,
    s: State,
    td: Option<f64>,
) -> Result<ProverFactors> {
    let cps = match steel.wall {
        Wall::Balanced => 1.0,
        Wall::Single { id, wt, e } => {
            if !(id > 0.0 && wt > 0.0 && e > 0.0) {
                return Err(invalid());
            }
            mpms12_2_4::cps(s.p, id, e, wt)
        }
    };
    let (ctl, cpl) = match liquid {
        Liquid::Hydrocarbon { group, rho60 } => hydrocarbon(group, rho60, s)?,
        Liquid::Water => (1.0, mpms12_2_4::cpl_water(s.p, mpms12_2_4::F_USC)),
    };
    let cts = cts(steel.expansion, s.t, td);
    if !(cts.is_finite() && cps.is_finite() && cpl.is_finite()) {
        return Err(invalid());
    }
    Ok(ProverFactors {
        cts,
        cps,
        ctl,
        cpl,
        ccf: f6(cts * cps * ctl * cpl),
    })
}

/// Factores del medidor maestro (§12.1.1, paso 13A, y §12.1.3). `t_prover` es la temperatura del
/// probador, a la que se refiere el agua.
pub fn meter_factors(liquid: Liquid, s: State, t_prover: f64, mmf: f64) -> Result<MeterFactors> {
    let (ctl, cpl) = match liquid {
        Liquid::Hydrocarbon { group, rho60 } => hydrocarbon(group, rho60, s)?,
        Liquid::Water => (
            water_ratio(t_prover, s.t),
            mpms12_2_4::cpl_water(s.p, mpms12_2_4::F_USC),
        ),
    };
    if !(mmf.is_finite() && mmf > 0.0 && cpl.is_finite() && ctl.is_finite()) {
        return Err(invalid());
    }
    Ok(MeterFactors {
        ctl,
        cpl,
        ccf: f6(mmf * ctl * cpl),
    })
}

/// Una corrida del medidor maestro contra el probador maestro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterRun {
    /// Volumen base del probador maestro; en un tanque, lectura de arriba menos la de abajo.
    pub bpv: f64,
    pub pulses: f64,
    pub prover: State,
    pub td: Option<f64>,
    pub meter: State,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterResult {
    pub prover: ProverFactors,
    pub gsv: f64,
    pub iv: f64,
    pub meter: MeterFactors,
    pub isv: f64,
    /// Factor de la corrida (IMMF), o el MMF con el promedio de los datos.
    pub mmf: f64,
    pub mmf_raw: f64,
}

impl Cited for MasterResult {
    fn cite(&self) -> Cite {
        N.at("§12.1.1")
    }
}

fn indicated(pulses: f64, nkf: f64) -> Result<f64> {
    if pulses.is_finite() && pulses > 0.0 && nkf.is_finite() && nkf > 0.0 {
        Ok(round_volume(pulses / nkf))
    } else {
        Err(invalid())
    }
}

/// Factor del medidor maestro en una corrida (§12.1.1, pasos 12A a 14A).
pub fn master_run(liquid: Liquid, steel: &Steel, nkf: f64, r: &MasterRun) -> Result<MasterResult> {
    if !(r.bpv.is_finite() && r.bpv > 0.0) {
        return Err(invalid());
    }
    let prover = prover_factors(liquid, steel, r.prover, r.td)?;
    let gsv = round_volume(r.bpv * prover.ccf);
    let iv = indicated(r.pulses, nkf)?;
    let meter = meter_factors(liquid, r.meter, r.prover.t, 1.0)?;
    let isv = round_volume(iv * meter.ccf);
    let mmf_raw = gsv / isv;
    Ok(MasterResult {
        prover,
        gsv,
        iv,
        meter,
        isv,
        mmf: f6(mmf_raw),
        mmf_raw,
    })
}

/// Las corridas promediadas en una sola (§9.5.2 y §12.1.2): temperaturas a 0,1 °F, presiones a
/// 1 psi y pulsos sin redondear.
pub fn average_run(runs: &[MasterRun]) -> Option<MasterRun> {
    let n = runs.len() as f64;
    let mean = |f: fn(&MasterRun) -> f64| runs.iter().map(f).sum::<f64>() / n;
    let state = |t: fn(&MasterRun) -> f64, p: fn(&MasterRun) -> f64| State {
        t: N.round(mean(t), 0.1),
        p: N.round(mean(p), 1.0),
    };
    (!runs.is_empty()).then(|| MasterRun {
        bpv: round_volume(mean(|r| r.bpv)),
        pulses: mean(|r| r.pulses),
        prover: state(|r| r.prover.t, |r| r.prover.p),
        td: runs
            .iter()
            .map(|r| r.td)
            .sum::<Option<f64>>()
            .map(|t| N.round(t / n, 0.1)),
        meter: state(|r| r.meter.t, |r| r.meter.p),
    })
}

/// Rango en % (§9.4), sin redondear, y promedio a 6 decimales.
pub fn range_percent(values: &[f64]) -> Option<f64> {
    mpms12_2_4::range_percent(values).ok()
}

/// ¿Está dentro de 0,020 %? Se compara con tres decimales, como lo informa la norma.
pub fn within(range: f64) -> bool {
    N.round(range, 0.001) <= RANGE_LIMIT
}

/// Promedio de factores a 6 decimales: los IMMF, o el MMF inicial y el final.
pub fn mean_factor(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| f6(values.iter().sum::<f64>() / values.len() as f64))
}

/// Promedio de volúmenes, redondeado como la Tabla 9.
pub fn mean_volume(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| round_volume(values.iter().sum::<f64>() / values.len() as f64))
}

/// Diferencia entre el MMF inicial y el final, en % (§9.2.2 e), sin signo ni redondeo.
pub fn drift_percent(start: f64, stop: f64) -> f64 {
    ((start - stop) * 100.0).abs()
}

/// Una pasada del probador de campo con el medidor maestro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldPass {
    pub pulses: f64,
    pub meter: State,
    pub prover: State,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldResult {
    pub iv: f64,
    pub meter: MeterFactors,
    pub isv: f64,
    pub prover: ProverFactors,
    /// Volumen de la pasada a 60 °F y 0 psig.
    pub vb: f64,
    pub vb_raw: f64,
}

impl Cited for FieldResult {
    fn cite(&self) -> Cite {
        N.at("§12.1.3 y §12.1.4")
    }
}

/// Volumen de una pasada (§12.1.3, pasos 3C y 4C), con el MMF promedio.
pub fn field_pass(
    liquid: Liquid,
    steel: &Steel,
    nkf: f64,
    mmf: f64,
    x: &FieldPass,
) -> Result<FieldResult> {
    let iv = indicated(x.pulses, nkf)?;
    let meter = meter_factors(liquid, x.meter, x.prover.t, mmf)?;
    let isv = round_volume(iv * meter.ccf);
    let prover = prover_factors(liquid, steel, x.prover, None)?;
    let vb_raw = isv / prover.ccf;
    Ok(FieldResult {
        iv,
        meter,
        isv,
        prover,
        vb: round_volume(vb_raw),
        vb_raw,
    })
}
