//! API MPMS 12.2.4 (1997, R2022): volumen base de un probador por extracción de agua
//! (waterdraw), en unidades USC (in³, °F, psig).
//!
//! Cada llenado de una medida de prueba: BMVa = BMV + SR (2 decimales), CCTS = CTStm / CTSp y
//! WD = BMVa · CTDW · CCTS (4 decimales, §12.1 paso 3). Por pasada: WDz = ΣWD, CPSp (§10.2.2.1;
//! 1 con doble pared, §10.2.2.2, o tanque abierto, §10.2.2.3), CPLp = 1 / (1 − Pp · F) para agua
//! (§10.1.2; 1 en un tanque abierto, que está a 0 psig) y WDzb = WDz / (CPSp · CPLp). En un
//! tanque, el volumen de cada corrida es CPV = WDzb − (SRu − SRl) + BPV objetivo (§12.2.3 paso 7).
//! El BPV es el promedio de los volúmenes aceptados, a 4 decimales en in³ (§8.1.12, Tabla 8);
//! el rango de repetibilidad es (máx − mín) / mín · 100 (§9.4). Redondeo en un paso, la mitad
//! hacia arriba (§7.1). El CTDW es dato: la norma lo toma de MPMS 11.2.3 y aquí no se calcula.

use crate::norm::{Cite, Cited, Norm, NormError, Reason};

const N: Norm = Norm::Mpms12_2_4;

fn r(x: f64, inc: f64) -> f64 {
    N.round(x, inc)
}

/// Compresibilidad del agua, 1/psi (§10.1.2 b).
pub const F_USC: f64 = 0.000_003_2;
/// Compresibilidad del agua, 1/kPa (§10.1.2 a).
pub const F_SI: f64 = 0.000_000_464;

/// CTS = 1 + (T − Tb) · G, a 6 decimales (§10.2.1.1, Tabla 7).
pub fn cts(t: f64, tb: f64, g: f64) -> f64 {
    r(1.0 + (t - tb) * g, 1e-6)
}

/// CPS = 1 + Pp · ID / (E · WT), a 6 decimales (§10.2.2.1).
pub fn cps(pp: f64, id: f64, e: f64, wt: f64) -> f64 {
    r(1.0 + pp * id / (e * wt), 1e-6)
}

/// CPL del agua = 1 / (1 − P · F), a 6 decimales (§10.1.2).
pub fn cpl_water(pp: f64, f: f64) -> f64 {
    r(1.0 / (1.0 - pp * f), 1e-6)
}

/// Un llenado de la medida de prueba.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    /// Volumen base de la medida (BMV) y lectura de su escala (SR, con su signo).
    pub bmv: f64,
    pub sr: f64,
    /// Temperatura del agua en la medida y coeficiente cúbico de la medida (Gcm).
    pub ttm: f64,
    pub gcm: f64,
    /// Corrección de la densidad del agua entre el probador y la medida (CTDW).
    pub ctdw: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FillResult {
    pub bmva: f64,
    pub ccts: f64,
    pub wd: f64,
}

/// Una pasada (o viaje en un sentido) del probador.
#[derive(Debug, Clone, PartialEq)]
pub struct PassInput {
    pub fills: Vec<Fill>,
    /// Temperatura y presión manométrica en el probador.
    pub tp: f64,
    pub pp: f64,
    /// Coeficiente cúbico del probador (Gc), diámetro interior, módulo y espesor de pared.
    pub gc: f64,
    pub id: f64,
    pub e: f64,
    pub wt: f64,
    /// Temperatura base (60 °F).
    pub tb: f64,
    /// Compresibilidad del agua (`F_USC` o `F_SI`).
    pub f: f64,
    /// Doble pared (§10.2.2.2) o tanque abierto (§10.2.2.3): CPSp = 1.
    pub double_wall: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassResult {
    pub fills: Vec<FillResult>,
    pub wdz: f64,
    pub cpsp: f64,
    pub cplp: f64,
    pub wdzb: f64,
}

/// Una pasada (§12.1).
pub fn pass(input: &PassInput) -> PassResult {
    let ctsp = cts(input.tp, input.tb, input.gc);
    let fills: Vec<FillResult> = input
        .fills
        .iter()
        .map(|l| {
            let bmva = r(l.bmv + l.sr, 0.01);
            let ccts = r(cts(l.ttm, input.tb, l.gcm) / ctsp, 1e-6);
            let wd = r(bmva * r(l.ctdw, 1e-6) * ccts, 1e-4);
            FillResult { bmva, ccts, wd }
        })
        .collect();
    let wdz = r(fills.iter().map(|x| x.wd).sum(), 1e-4);
    let cpsp = if input.double_wall {
        1.0
    } else {
        cps(input.pp, input.id, input.e, input.wt)
    };
    let cplp = cpl_water(input.pp, input.f);
    PassResult {
        fills,
        wdz,
        cpsp,
        cplp,
        wdzb: r(wdz / (cpsp * cplp), 1e-4),
    }
}

/// Volumen calibrado de una corrida de un tanque abierto, CPV = WDzb − (SRu − SRl) + BPV
/// objetivo (§12.2.3 paso 7), todo en in³ y a 4 decimales (Tabla 8).
pub fn tank_cpv(wdzb: f64, sru: f64, srl: f64, target: f64) -> f64 {
    r(wdzb - (sru - srl) + target, 1e-4)
}

/// Pulgadas cúbicas de un galón y de un barril (§12.2.3 paso 7).
pub const IN3_PER_GAL: f64 = 231.0;
pub const IN3_PER_BBL: f64 = 9702.0;

/// Decimales del BPV en galones según su tamaño (Tabla 8).
pub fn gal_decimals(gal: f64) -> usize {
    match gal.abs() {
        x if x >= 1000.0 => 2,
        x if x >= 100.0 => 3,
        x if x >= 10.0 => 4,
        _ => 5,
    }
}

/// Decimales del BPV en barriles según su tamaño (Tabla 8).
pub fn bbl_decimals(bbl: f64) -> usize {
    match bbl.abs() {
        x if x >= 10.0 => 4,
        x if x >= 1.0 => 5,
        _ => 6,
    }
}

/// Rango de repetibilidad en %, sin redondear (§9.4; el límite es 0,020 %, §9.1 a §9.3).
pub fn range_percent(volumes: &[f64]) -> Result<f64, NormError> {
    if volumes.len() < 2 {
        return Err(N.at("§9.4").error(Reason::at_least(volumes.len(), 2)));
    }
    let max = volumes.iter().copied().fold(f64::NAN, f64::max);
    let min = volumes.iter().copied().fold(f64::NAN, f64::min);
    if min > 0.0 {
        Ok((max - min) / min * 100.0)
    } else {
        Err(N.at("§9.4").error(Reason::Invalid))
    }
}

/// BPV = promedio de los volúmenes aceptados, a 4 decimales en in³ (§8.1.12, Tabla 8).
pub fn bpv(volumes: &[f64]) -> Result<f64, NormError> {
    if volumes.is_empty() {
        return Err(N.at("§8.1.12").error(Reason::at_least(0, 1)));
    }
    Ok(r(volumes.iter().sum::<f64>() / volumes.len() as f64, 1e-4))
}

impl Cited for PassResult {
    fn cite(&self) -> Cite {
        N.at("§10 y §12")
    }
}
