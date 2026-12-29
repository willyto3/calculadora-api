//! API MPMS 4.9.4 (2010, R2021), Anexo A: volumen base de un probador por el método gravimétrico,
//! pesando el agua que desplaza, en unidades USC (in, psig, °F, ft) o SI (mm, kPag, °C, m).
//!
//! Por pasada: masa corregida por el empuje del aire (§A.2, §A.3 y §A.6), volumen con la densidad
//! del agua (§A.4, §A.5 y §A.7) y paso a condiciones de referencia con CTSp, CPSp y CPLp (§A.8 a
//! §A.10). Densidades y factores a 6 decimales, y masas y volúmenes a 0,001 g y 0,001 mL en cada
//! paso; solo la densidad del agua con sales sigue sin redondear. Así salen todos los valores
//! que imprimen los Anexos B y C.

use crate::calculator::TempUnit;
use crate::mpms11_1::{OutOfRange, RangeError, Result};
use crate::mpms12_2_5::{Expansion, Steel, Wall};
use crate::norm::{Cite, Cited, Norm};
use crate::{mpms11_4_1, mpms12_2_4};

const N: Norm = Norm::Mpms4_9_4;

/// Densidad de referencia de las pesas, g/cm³, que la norma recomienda (§A.3, nota).
pub const REFERENCE_WEIGHTS: f64 = 8.0;
/// Conductividad, µS/cm, desde la que el agua ya no sirve (§A.5).
pub const MAX_CONDUCTIVITY: f64 = 1000.0;
/// Rango de la ecuación de densidad del agua, °C (§A.4).
pub const WATER_RANGE_C: (f64, f64) = (1.0, 40.0);
/// Corridas seguidas: en un probador de desplazamiento y en un tanque (§5.2.10).
pub const DISPLACEMENT_RUNS: usize = 3;
pub const TANK_RUNS: usize = 2;
/// Cambio mínimo de caudal entre corridas, % (§5.2.9).
pub const FLOW_CHANGE: f64 = 25.0;
/// Mililitros por galón y por barril.
pub const ML_PER_GAL: f64 = 3_785.411_784;
pub const ML_PER_BBL: f64 = 158_987.294_928;

/// Densidad del aire normal con la que se certifican las pesas, g/cm³ (§A.3).
const AIR_REFERENCE: f64 = 0.0012;

fn f6(x: f64) -> f64 {
    N.round(x, 1e-6)
}

fn f3(x: f64) -> f64 {
    N.round(x, 0.001)
}

/// Unidades de los datos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    /// in, psi, °F y ft; referencia a 60 °F y 0 psig.
    Usc,
    /// mm, kPa, °C y m; referencia a 15 °C y 0 kPag.
    Si,
}

impl System {
    pub fn base_temperature(self) -> f64 {
        match self {
            System::Usc => 60.0,
            System::Si => 15.0,
        }
    }

    pub fn to_c(self, t: f64) -> f64 {
        match self {
            System::Usc => TempUnit::F.to_c(t),
            System::Si => t,
        }
    }

    /// Compresibilidad del agua, 1/psi o 1/kPa (§A.8.3).
    pub fn water_compressibility(self) -> f64 {
        match self {
            System::Usc => mpms12_2_4::F_USC,
            System::Si => mpms12_2_4::F_SI,
        }
    }
}

fn polynomial(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |s, c| s * x + c)
}

/// Densidad del aire seco, g/cm³, por la elevación y la temperatura (Ec. A.1 y A.2).
pub fn air_density(system: System, elevation: f64, t: f64) -> f64 {
    let (h, rankine) = match system {
        System::Usc => (0.032 * elevation, t + 459.67),
        System::Si => (0.104_986_9 * elevation, 1.8 * t + 491.67),
    };
    0.001_223_068 * (1.0 - h / 1000.0) * (519.67 / rankine)
}

/// Densidad del agua destilada a la temperatura de la prueba, g/cm³ (Ec. A.4 y A.5).
pub fn distilled_density(system: System, t: f64) -> f64 {
    mpms11_4_1::density(system.to_c(t)) / 1000.0
}

/// Densidad del agua de mar de referencia, g/cm³ (Ec. A.6 y A.7).
pub fn seawater_density(system: System, t: f64) -> f64 {
    match system {
        System::Si => polynomial(
            &[
                1.028_106,
                -5.351_166_2e-5,
                -7.008_371e-6,
                1.104_95e-7,
                -3.801_522_2e-9,
                1.130_791_8e-10,
                -1.949_692_9e-12,
                1.396_870_3e-14,
            ],
            t,
        ),
        System::Usc => polynomial(
            &[
                1.025_515_4,
                2.681_641_2e-4,
                -9.808_527_01e-6,
                1.913_420_7e-7,
                -2.807_639_2e-9,
                2.551_868_6e-11,
                -1.285_887_0e-13,
                2.744_044_2e-16,
            ],
            t,
        ),
    }
}

/// Conductividad del agua de mar de referencia, µS/cm (Ec. A.8 y A.9).
pub fn seawater_conductivity(system: System, t: f64) -> f64 {
    1e6 * match system {
        System::Si => polynomial(
            &[
                2.904_802_2e-2,
                8.609_272_7e-4,
                4.758_484_8e-6,
                -3.018_181_8e-8,
                3.636_363_7e-11,
                -1.270_343_1e-20,
            ],
            t,
        ),
        System::Usc => polynomial(
            &[
                1.542_991_9e-2,
                3.672_511_1e-4,
                2.004_359_8e-6,
                -5.822_122_4e-9,
                4.513_995_9e-12,
                -1.805_963_3e-15,
            ],
            t,
        ),
    }
}

/// Densidad del agua de la calibración, g/cm³: destilada, o corregida por su conductividad en
/// µS/cm (Ec. A.10 y A.11). Con la mezcla, sin redondear.
pub fn water_density(system: System, t: f64, conductivity: f64) -> f64 {
    let pure = f6(distilled_density(system, t));
    if conductivity <= 0.0 {
        return pure;
    }
    let sea = f6(seawater_density(system, t));
    pure + (sea - pure) * conductivity / N.round(seawater_conductivity(system, t), 1e-6)
}

/// Lo que no cambia entre pasadas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setup {
    pub system: System,
    pub elevation: f64,
    /// Densidad de las pesas, g/cm³: la de referencia y la de las de campo.
    pub reference: f64,
    pub weights: f64,
    /// Coeficientes en 1/°F o 1/°C; ID y espesor en in o mm; módulo en psi o kPa.
    pub steel: Steel,
}

/// Una pasada, o un llenado del tanque.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    /// Masa aparente del agua (lectura de la balanza), g.
    pub mass: f64,
    pub air: f64,
    /// Temperatura de la varilla de los detectores externos.
    pub shaft: Option<f64>,
    /// Temperatura del agua en el probador, y presión manométrica.
    pub t: f64,
    pub p: f64,
    /// µS/cm; cero con agua destilada.
    pub conductivity: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassResult {
    pub air: f64,
    /// Densidad del agua, sin redondear cuando lleva sales.
    pub water: f64,
    pub cbw: f64,
    /// Masa corregida, g, y volumen a la temperatura de la prueba, mL.
    pub true_mass: f64,
    pub dispensed: f64,
    pub cts: f64,
    pub ctsp: f64,
    pub cpsp: f64,
    pub cplp: f64,
    /// Volumen corregido por la temperatura del acero (WD), mL.
    pub wd: f64,
    /// Volumen de la pasada a condiciones de referencia (WDzb), mL.
    pub volume: f64,
}

impl Cited for PassResult {
    fn cite(&self) -> Cite {
        N.at("Anexo A")
    }
}

fn cts(s: &Setup, x: &Pass) -> f64 {
    let tb = s.system.base_temperature();
    match s.steel.expansion {
        Expansion::Cubical(g) => mpms12_2_4::cts(x.t, tb, g),
        Expansion::External { area, linear } => {
            f6((1.0 + (x.t - tb) * area) * (1.0 + (x.shaft.unwrap_or(x.t) - tb) * linear))
        }
    }
}

/// Volumen de una pasada a condiciones de referencia.
pub fn pass(s: &Setup, x: &Pass) -> Result<PassResult> {
    let bad = Err(OutOfRange(RangeError::InvalidReading));
    let cpsp = match s.steel.wall {
        Wall::Balanced => 1.0,
        Wall::Single { id, wt, e } => {
            if !(id > 0.0 && wt > 0.0 && e > 0.0) {
                return bad;
            }
            mpms12_2_4::cps(x.p, id, e, wt)
        }
    };
    // Las pesas y el agua pesan más que el aire: con menos, la corrección no tiene sentido.
    if !(x.mass > 0.0 && s.reference > 0.1 && s.weights > 0.1 && x.conductivity >= 0.0) {
        return bad;
    }
    let air = f6(air_density(s.system, s.elevation, x.air));
    let water = water_density(s.system, x.t, x.conductivity);
    let cbw = f6(
        (1.0 - AIR_REFERENCE / s.reference) / (1.0 - AIR_REFERENCE / s.weights)
            * (1.0 - air / s.weights)
            / (1.0 - air / water),
    );
    let true_mass = f3(x.mass * cbw);
    let dispensed = f3(true_mass / water);
    let cts = cts(s, x);
    let ctsp = f6(1.0 / cts);
    let cplp = mpms12_2_4::cpl_water(x.p, s.system.water_compressibility());
    let wd = f3(dispensed * ctsp);
    let volume = f3(wd / (cpsp * cplp));
    if !(volume.is_finite() && volume > 0.0) {
        return bad;
    }
    Ok(PassResult {
        air,
        water,
        cbw,
        true_mass,
        dispensed,
        cts,
        ctsp,
        cpsp,
        cplp,
        wd,
        volume,
    })
}

/// BPV: promedio de los volúmenes aceptados, a 0,001 mL (Ec. A.26).
pub fn bpv(volumes: &[f64]) -> Option<f64> {
    (!volumes.is_empty()).then(|| f3(volumes.iter().sum::<f64>() / volumes.len() as f64))
}
