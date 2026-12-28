//! API MPMS 19.1 (2017, R2022): pérdida anual por evaporación en tanques de techo fijo, suma de
//! la pérdida en reposo y la de trabajo (§4). Es una estimación, no una medición.
//!
//! Unidades de la norma: ft, psia o psig, °R (aquí se piden °F), Btu/(ft²·día), bbl/año y
//! lb/año. Las propiedades del producto y la meteorología vienen de MPMS 19.4 y son datos de
//! entrada: no se incluyen sus tablas.
//!
//! El ejemplo de la norma (§5) redondea cada intermedio a dos o tres cifras; aquí se calcula sin
//! redondear.

use crate::norm::{Cite, Cited, Norm};
use std::f64::consts::PI;

const N: Norm = Norm::Mpms19_1;

/// Constante de los gases, psia·ft³/(lb-mol·°R) (§4.2.6).
const R: f64 = 10.731;
/// Pies cúbicos por barril como los escribe la norma (Ec. 22b y 24b).
pub const FT3_PER_BBL: f64 = 5.614;
/// Presión atmosférica y ajustes de la válvula de venteo si no se conocen (§4.2.5).
pub const DEFAULT_ATMOSPHERE: f64 = 14.7;
pub const DEFAULT_VENT: f64 = 0.03;

const RANKINE: f64 = 459.67;

/// °R → °F.
pub fn r_to_f(t: f64) -> f64 {
    t - RANKINE
}

/// Forma del techo; sin su dato se usa el valor por defecto de la norma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Roof {
    Flat,
    /// Pendiente (subida sobre avance).
    Cone(Option<f64>),
    /// Altura del domo, ft.
    Dome(Option<f64>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tank {
    /// Cilindro vertical; medidas en ft.
    Vertical {
        diameter: f64,
        shell: f64,
        max_level: f64,
        min_level: f64,
        /// Nivel promedio, si se conoce.
        average_level: Option<f64>,
        roof: Roof,
    },
    Horizontal {
        length: f64,
        diameter: f64,
    },
}

/// De qué depende la temperatura del vapor (°F).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Climate {
    /// Tanque sin aislar, o aislado solo en la pared: ciclo diario del ambiente.
    Ambient {
        max: f64,
        min: f64,
        /// Btu/(ft²·día) sobre una superficie horizontal.
        insolation: f64,
        /// Absortancia solar de la pintura.
        absorptance: f64,
        /// Temperatura del líquido, si se conoce.
        bulk: Option<f64>,
    },
    /// Aislado en pared y techo, o enterrado: sin pérdida en reposo.
    Insulated { bulk: f64 },
    /// Aislado y con calentamiento cíclico del líquido.
    Cycles {
        bulk: f64,
        max: f64,
        min: f64,
        per_year: f64,
    },
}

/// Presión de vapor verdadera del producto, psia (MPMS 19.4 §4.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VaporPressure {
    /// Constantes A y B (°R) de la ecuación de dos constantes.
    Constants { a: f64, b: f64 },
    /// Valores ya buscados a la temperatura de la superficie y, si hacen falta, a su máxima y su
    /// mínima.
    Values {
        average: f64,
        extremes: Option<(f64, f64)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Movement {
    /// Producto que pasa por el tanque, bbl/año.
    Throughput(f64),
    /// Suma anual de las subidas de nivel, ft/año.
    LevelRises(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vents {
    /// Ajuste máximo de presión, PBX, psig.
    pub max: f64,
    /// Ajuste mínimo, PBN, psig: negativo si es de vacío; positivo, menor que el máximo, en un
    /// tanque que se mantiene a presión (§4.2.5).
    pub min: f64,
    /// Presión atmosférica del sitio, psia.
    pub atmosphere: f64,
    /// Techo o pared empernados o remachados, que no cierran al gas: sin rango de venteo.
    pub leaky: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Input {
    pub tank: Tank,
    pub climate: Climate,
    pub pressure: VaporPressure,
    /// Peso molecular del vapor, lb/lb-mol.
    pub vapor_weight: f64,
    pub crude: bool,
    pub movement: Movement,
    pub vents: Vents,
}

/// Por qué no hay resultado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Problem {
    /// Medidas o niveles que no caben en el tanque.
    Tank,
    /// Temperaturas, insolación o absortancia imposibles.
    Climate,
    /// Un dato del producto, del movimiento o de los venteos imposible.
    Data,
    /// Hace falta la presión de vapor a la temperatura máxima y mínima de la superficie.
    NeedsExtremes,
    /// La presión de vapor llega a la atmosférica: el producto hierve y la norma no vale (§1).
    Boiling,
}

/// Temperaturas en °R.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperatures {
    /// Del líquido, TB.
    pub bulk: f64,
    /// De la superficie del líquido, TLA; máxima y mínima, TLX y TLN.
    pub surface: f64,
    pub surface_max: f64,
    pub surface_min: f64,
    /// Del vapor, TV, y su rango, ΔTV.
    pub vapor: f64,
    pub vapor_range: f64,
}

/// Con qué ecuación salió KE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expansion {
    /// Ec. 13b, para producto poco volátil y venteo típico.
    LowVolatility,
    /// Ec. 13c, la general.
    General,
    /// Sin ciclos de temperatura no hay pérdida en reposo.
    NoCycles,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loss {
    pub temperatures: Temperatures,
    /// Diámetro equivalente, ft.
    pub diameter: f64,
    /// Altura del espacio de vapor, HVO, ft.
    pub outage: f64,
    pub vapor_pressure: f64,
    /// La presión de vapor a la máxima y a la mínima de la superficie, si se conocen.
    pub extremes: Option<(f64, f64)>,
    /// Densidad del vapor, WV, lb/ft³.
    pub vapor_density: f64,
    pub expansion: f64,
    pub expansion_by: Expansion,
    pub saturation: f64,
    /// Rotaciones por año, N.
    pub turnovers: f64,
    pub turnover_factor: f64,
    pub product_factor: f64,
    pub vent_factor: f64,
    /// Volumen que empuja el vapor al llenar, VQ, ft³/año.
    pub displaced: f64,
    /// Pérdidas, lb/año.
    pub standing: f64,
    pub working: f64,
    pub total: f64,
}

impl Cited for Loss {
    fn cite(&self) -> Cite {
        N.at("§4")
    }
}

/// Temperaturas (§4.2.4 a §4.2.6). No dependen del producto: con la de la superficie se busca la
/// presión de vapor.
pub fn temperatures(c: &Climate) -> Option<Temperatures> {
    let ok = |t: f64| t.is_finite() && t > -RANKINE;
    match *c {
        Climate::Ambient {
            max,
            min,
            insolation,
            absorptance,
            bulk,
        } => {
            if !ok(max)
                || !ok(min)
                || max < min
                || !(insolation.is_finite() && insolation >= 0.0)
                || !(0.0..=1.0).contains(&absorptance)
                || bulk.is_some_and(|t| !ok(t))
            {
                return None;
            }
            let sun = absorptance * insolation;
            let air = (max + min) / 2.0 + RANKINE;
            let bulk = bulk.map_or(air + 0.003 * sun, |t| t + RANKINE);
            let surface = 0.4 * air + 0.6 * bulk + 0.005 * sun;
            let vapor_range = 0.7 * (max - min) + 0.02 * sun;
            Some(Temperatures {
                bulk,
                surface,
                surface_max: surface + 0.25 * vapor_range,
                surface_min: surface - 0.25 * vapor_range,
                vapor: 0.7 * air + 0.3 * bulk + 0.009 * sun,
                vapor_range,
            })
        }
        Climate::Insulated { bulk } => ok(bulk).then_some(Temperatures {
            bulk: bulk + RANKINE,
            surface: bulk + RANKINE,
            surface_max: bulk + RANKINE,
            surface_min: bulk + RANKINE,
            vapor: bulk + RANKINE,
            vapor_range: 0.0,
        }),
        Climate::Cycles { bulk, max, min, .. } => {
            (ok(bulk) && ok(max) && ok(min) && min <= bulk && bulk <= max).then_some(Temperatures {
                bulk: bulk + RANKINE,
                surface: bulk + RANKINE,
                surface_max: max + RANKINE,
                surface_min: min + RANKINE,
                vapor: bulk + RANKINE,
                vapor_range: max - min,
            })
        }
    }
}

/// Altura equivalente bajo el techo, HRO, ft (Ec. 6a a 6f).
pub fn roof_outage(diameter: f64, roof: Roof) -> f64 {
    match roof {
        Roof::Flat => 0.0,
        Roof::Cone(Some(slope)) => slope * diameter / 2.0 / 3.0,
        Roof::Cone(None) => diameter / 96.0,
        Roof::Dome(Some(h)) => h / 2.0 + 2.0 * h.powi(3) / (3.0 * diameter.powi(2)),
        Roof::Dome(None) => 0.0686 * diameter,
    }
}

/// Diámetro, altura del espacio de vapor y recorrido del nivel, ft (§4.2.2, §4.2.3 y Ec. 25).
fn geometry(t: &Tank) -> Option<(f64, f64, f64)> {
    let pos = |x: f64| x.is_finite() && x > 0.0;
    match *t {
        Tank::Vertical {
            diameter,
            shell,
            max_level,
            min_level,
            average_level,
            roof,
        } => {
            let average = average_level.unwrap_or((max_level + min_level) / 2.0);
            let roof_ok = match roof {
                Roof::Cone(Some(x)) => pos(x),
                // Un domo no pasa de media esfera.
                Roof::Dome(Some(x)) => pos(x) && x <= diameter / 2.0,
                _ => true,
            };
            if !pos(diameter)
                || !pos(shell)
                || !(0.0..=shell).contains(&max_level)
                || !(min_level >= 0.0 && min_level < max_level)
                || !(min_level..=max_level).contains(&average)
                || !roof_ok
            {
                return None;
            }
            Some((
                diameter,
                shell - average + roof_outage(diameter, roof),
                max_level - min_level,
            ))
        }
        Tank::Horizontal { length, diameter } => (pos(length) && pos(diameter)).then(|| {
            (
                (4.0 * length * diameter / PI).sqrt(),
                PI * diameter / 8.0,
                PI * diameter / 4.0,
            )
        }),
    }
}

/// Factor de rotación, KN (Ec. 23a y 23b).
pub fn turnover_factor(n: f64) -> f64 {
    if n <= 36.0 {
        1.0
    } else {
        (180.0 + n) / (6.0 * n)
    }
}

/// Factor por el ajuste de los venteos, KB (§4.3.5). Con el rango típico o menor vale 1.
pub fn vent_factor(kn: f64, v: &Vents, pva: f64) -> f64 {
    if v.leaky || v.max - v.min <= 2.0 * DEFAULT_VENT + 1e-9 {
        return 1.0;
    }
    let normal = (v.max + v.min) / 2.0 + v.atmosphere;
    let relief = v.max + v.atmosphere;
    if kn * relief / normal <= 1.0 {
        1.0
    } else {
        // La Ec. 27b no tiene piso, pero una pérdida negativa no existe.
        ((normal / kn - pva) / (relief - pva)).clamp(0.0, 1.0)
    }
}

/// Pérdida anual en reposo, de trabajo y total (§4).
pub fn loss(x: &Input) -> Result<Loss, Problem> {
    let t = temperatures(&x.climate).ok_or(Problem::Climate)?;
    let (d, outage, travel) = geometry(&x.tank).ok_or(Problem::Tank)?;
    let v = &x.vents;
    let nonneg = |a: f64| a.is_finite() && a >= 0.0;
    if !nonneg(v.max)
        || !(v.min.is_finite() && (v.min <= 0.0 || v.min < v.max) && v.min + v.atmosphere > 0.0)
        || !(v.atmosphere.is_finite() && v.atmosphere > 0.0)
        || !(x.vapor_weight.is_finite() && x.vapor_weight > 0.0)
    {
        return Err(Problem::Data);
    }
    let area = PI * d * d / 4.0;
    let (displaced, rises) = match x.movement {
        Movement::Throughput(q) => (FT3_PER_BBL * q, FT3_PER_BBL * q / area),
        Movement::LevelRises(h) => (h * area, h),
    };
    if !nonneg(displaced) {
        return Err(Problem::Data);
    }
    let (pva, extremes) = match x.pressure {
        VaporPressure::Constants { a, b } => {
            let p = |t: f64| (a - b / t).exp();
            (p(t.surface), Some((p(t.surface_max), p(t.surface_min))))
        }
        VaporPressure::Values { average, extremes } => (average, extremes),
    };
    if !nonneg(pva) || extremes.is_some_and(|(hi, lo)| !nonneg(lo) || lo > pva || pva > hi) {
        return Err(Problem::Data);
    }
    if pva >= v.atmosphere {
        return Err(Problem::Boiling);
    }
    let vent_range = if v.leaky { 0.0 } else { v.max - v.min };
    let cycles = match x.climate {
        Climate::Ambient { .. } => 365.0,
        Climate::Insulated { .. } => 0.0,
        Climate::Cycles { per_year, .. } if nonneg(per_year) => per_year,
        Climate::Cycles { .. } => return Err(Problem::Climate),
    };
    let ambient = matches!(x.climate, Climate::Ambient { .. });
    let (expansion, expansion_by) = if cycles == 0.0 {
        (0.0, Expansion::NoCycles)
    } else if ambient && pva <= 0.1 && vent_range <= 0.063 {
        (0.0018 * t.vapor_range, Expansion::LowVolatility)
    } else {
        let (hi, lo) = extremes.ok_or(Problem::NeedsExtremes)?;
        let k = t.vapor_range / t.surface + (hi - lo - vent_range) / (v.atmosphere - pva);
        (k.clamp(0.0, 1.0), Expansion::General)
    };
    let saturation = 1.0 / (1.0 + 0.053 * pva * outage);
    let vapor_density = x.vapor_weight * pva / (R * t.vapor);
    let turnovers = rises / travel;
    let kn = turnover_factor(turnovers);
    let kb = vent_factor(kn, v, pva);
    let kc = if x.crude { 0.75 } else { 1.0 };
    let standing = cycles * area * outage * expansion * saturation * vapor_density;
    let working = displaced * kn * kc * kb * vapor_density;
    Ok(Loss {
        temperatures: t,
        diameter: d,
        outage,
        vapor_pressure: pva,
        extremes,
        vapor_density,
        expansion,
        expansion_by,
        saturation,
        turnovers,
        turnover_factor: kn,
        product_factor: kc,
        vent_factor: kb,
        displaced,
        standing,
        working,
        total: standing + working,
    })
}
