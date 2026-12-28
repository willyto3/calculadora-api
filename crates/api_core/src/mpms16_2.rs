//! API MPMS 16.2 (1994, R2012): masa de líquido en tanques cilíndricos verticales por presión
//! hidrostática (HTG), Apéndice A. La biblioteca de normas la anota como retirada por API en 2023.
//!
//! P1 es el sensor cerca del fondo, P2 el de más arriba, dentro del líquido, y P3 el del vapor,
//! bajo el techo. La diferencia P1 − P2 da la densidad; P1 − P3, la masa por unidad de área.
//!
//! La unidad de presión decide el sistema (Tabla A-1): con Pa, kPa, mbar o bar, el nivel va en
//! m, el volumen en m³, la densidad en kg/m³ y la masa en kg; con in H2O (a 68 °F) o psig, en
//! ft, ft³, lb/ft³ y lb.

use crate::mpms11_1::Group;
use crate::norm::{Cite, Cited, Norm};

const N: Norm = Norm::Mpms16_2;

/// Pies cúbicos en un barril: 42 gal de 231 in³.
pub const FT3_PER_BBL: f64 = 42.0 * 231.0 / 1728.0;

/// kg/m³ en una lb/ft³: 0,45359237 kg en (0,3048 m)³.
const KGM3_PER_LB_FT3: f64 = 0.45359237 / (0.3048 * 0.3048 * 0.3048);

/// Líquido sobre P2, como fracción de H, por debajo del cual la densidad es dudosa. Si P2 está en
/// el vapor, A.3 y A.4 dan un nivel igual a H y el ruido de los sensores lo pone a un lado o al
/// otro. El 2 % es criterio nuestro: la norma no da número.
const P2_MARGIN: f64 = 0.02;

/// Unidad de las presiones manométricas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressure {
    Pa,
    KPa,
    Mbar,
    Bar,
    /// Pulgadas de agua a 68 °F.
    InH2O,
    Psig,
}

impl Pressure {
    /// Constante N de la Tabla A-1.
    pub fn n(self) -> f64 {
        match self {
            Pressure::Pa => 1.0,
            Pressure::KPa => 1000.0,
            Pressure::Mbar => 100.0,
            Pressure::Bar => 100_000.0,
            Pressure::InH2O => 167.0791,
            Pressure::Psig => 4633.063,
        }
    }

    pub fn is_si(self) -> bool {
        !matches!(self, Pressure::InH2O | Pressure::Psig)
    }

    /// Gravedad estándar en el sistema de la unidad (D.1), m/s² o ft/s².
    pub fn standard_gravity(self) -> f64 {
        if self.is_si() { 9.80665 } else { 32.17404856 }
    }

    /// Densidades que MPMS 11.1-2004 acepta a la temperatura de medida, lo más ancho de sus tres
    /// grupos (§11.1.6.2 paso 1), en la unidad del sistema. Fuera de ahí no hay crudo ni producto.
    /// La norma 16.2 no fija rango: compararlo es criterio nuestro.
    pub fn density_limits(self) -> (f64, f64) {
        let k = if self.is_si() { 1.0 } else { KGM3_PER_LB_FT3 };
        let limits = Group::ALL.map(Group::observed_limits);
        (
            limits.iter().map(|x| x.0).fold(f64::INFINITY, f64::min) / k,
            limits.iter().map(|x| x.1).fold(0.0, f64::max) / k,
        )
    }

    /// Densidad del aire del ejemplo D.2: 1,2 kg/m³ o su equivalente en lb/ft³.
    pub fn example_air(self) -> f64 {
        if self.is_si() { 1.2 } else { 0.074914 }
    }
}

/// De dónde sale la densidad del líquido (A.3 y Nota 9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Density {
    /// Con P2 y la distancia vertical H entre los sensores P1 y P2.
    Sensors {
        p2: f64,
        h: f64,
    },
    Manual(f64),
}

/// Presión y vapor bajo un techo fijo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vapor {
    pub p3: f64,
    /// Distancia vertical entre los sensores P1 y P3, Ht.
    pub ht: f64,
    /// Densidad del vapor, DV. Sin ella vale la del aire (Notas 10 y 11).
    pub dv: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub unit: Pressure,
    pub p1: f64,
    pub density: Density,
    /// Sin P3 (techo flotante o venteo abierto): el vapor es aire.
    pub vapor: Option<Vapor>,
    /// Gravedad local.
    pub g: f64,
    /// Densidad del aire ambiente, DA.
    pub air: f64,
    /// Altura del sensor P1 sobre el punto de referencia HTG, Hb.
    pub hb: f64,
    /// Altura del punto de referencia HTG sobre el de la tabla de aforo, Ho.
    pub ho: f64,
}

/// Densidad y nivel, que no necesitan la tabla de aforo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    pub density: f64,
    /// Nivel desde el punto de referencia de la tabla de aforo, L.
    pub level: f64,
    /// Masa por unidad de área sobre el sensor P1 (el corchete de A.6).
    pub head: f64,
}

impl Level {
    /// ¿El líquido apenas pasa del sensor P2? Entonces P2 puede estar en el vapor y la densidad no
    /// valer (§5.3 y §6.1.1).
    pub fn barely_covers_p2(&self, x: &Reading) -> bool {
        matches!(x.density, Density::Sensors { h, .. }
            if self.level - x.hb - x.ho < h * (1.0 + P2_MARGIN))
    }
}

impl Cited for Level {
    fn cite(&self) -> Cite {
        N.at("Apéndice A, A.3 y A.4")
    }
}

/// Por qué los datos no dan un resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Un dato imposible: presión, gravedad, altura o densidad.
    Data,
    /// La densidad del líquido no pasa de la del vapor o el aire.
    LightLiquid,
    /// El líquido no cubre el sensor P2: la densidad ya no se puede medir y se usa la última
    /// (§5.3 y §6.1.1).
    P2Uncovered,
    /// El nivel queda por debajo de P1 o por encima de P3.
    Level,
    /// Los volúmenes no caben uno en otro.
    Volumes,
    /// El techo pesa más que el líquido.
    Roof,
}

/// Densidad (A.3) y nivel (A.4).
pub fn level(x: &Reading) -> Result<Level, Problem> {
    let n = x.unit.n();
    let base = [x.p1, x.g, x.air, x.hb, x.ho];
    if base.iter().any(|v| !v.is_finite()) || x.p1 <= 0.0 || x.g <= 0.0 || x.air < 0.0 || x.hb < 0.0
    {
        return Err(Problem::Data);
    }
    let density = match x.density {
        Density::Sensors { p2, h } if h > 0.0 && p2.is_finite() && p2 < x.p1 => {
            n * (x.p1 - p2) / (x.g * h) + x.air
        }
        Density::Manual(d) if d.is_finite() => d,
        _ => return Err(Problem::Data),
    };
    let (p3, ht, dv) = match x.vapor {
        Some(v) if v.p3.is_finite() && v.ht > 0.0 => (v.p3, v.ht, v.dv.unwrap_or(x.air)),
        Some(_) => return Err(Problem::Data),
        // Con DV = DA la altura Ht se cancela en A.4 y A.6.
        None => (0.0, 0.0, x.air),
    };
    if dv.is_nan() || dv < 0.0 {
        return Err(Problem::Data);
    }
    if density <= dv {
        return Err(Problem::LightLiquid);
    }
    let pressure = n * (x.p1 - p3) / x.g;
    let above = (pressure - ht * (dv - x.air)) / (density - dv);
    let level = x.ho + x.hb + above;
    // A.6 escribe la altura del vapor como Ht + Hb − L, es decir con L medido desde el punto de
    // referencia HTG; con Ho distinto de cero hay que descontarlo.
    let head = pressure - dv * (ht - above) + x.air * ht;
    if above.is_nan() || above <= 0.0 || level <= 0.0 || (x.vapor.is_some() && above > ht) {
        return Err(Problem::Level);
    }
    if matches!(x.density, Density::Sensors { h, .. } if above <= h * (1.0 + 1e-9)) {
        return Err(Problem::P2Uncovered);
    }
    Ok(Level {
        density,
        level,
        head,
    })
}

/// Volúmenes de la tabla de aforo y masa del techo flotante.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tank {
    /// Volumen de la tabla al nivel L, V.
    pub volume: f64,
    /// Volumen por debajo del sensor P1 (a Hb + Ho), Yb.
    pub heel: f64,
    /// Agua libre, VW.
    pub water: f64,
    /// Masa del techo flotante, WR.
    pub roof: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mass {
    /// Área equivalente, AE.
    pub area: f64,
    /// Masa sobre el sensor P1, Mt.
    pub head: f64,
    /// Masa por debajo del sensor P1, Mb.
    pub heel: f64,
    /// Masa del producto, M.
    pub mass: f64,
    /// Masa aparente en aire, Ma.
    pub in_air: f64,
}

impl Cited for Mass {
    fn cite(&self) -> Cite {
        N.at("Apéndice A, A.5 a A.9")
    }
}

/// Masa del producto (A.5 a A.9).
pub fn mass(x: &Reading, t: &Tank) -> Result<Mass, Problem> {
    let l = level(x)?;
    let v = [t.volume, t.heel, t.water, t.roof];
    if v.iter().any(|a| !a.is_finite() || *a < 0.0) || t.volume <= t.heel || t.water > t.heel {
        return Err(Problem::Volumes);
    }
    let area = (t.volume - t.heel) / (l.level - x.hb - x.ho);
    let head = area * l.head;
    let heel = (t.heel - t.water) * l.density;
    let mass = head + heel - t.roof;
    if mass <= 0.0 {
        return Err(Problem::Roof);
    }
    Ok(Mass {
        area,
        head,
        heel,
        mass,
        in_air: mass * (1.0 - x.air / l.density),
    })
}

/// Exactitud de la masa en ± % de la lectura (A.10), con las de P1, la gravedad local y el área.
pub fn accuracy(p1: f64, g: f64, area: f64) -> Option<f64> {
    [p1, g, area]
        .iter()
        .all(|x| *x >= 0.0 && x.is_finite())
        .then(|| (p1 * p1 + g * g + area * area).sqrt())
}
