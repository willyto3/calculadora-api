//! API MPMS 14.5 (GPA 2172, 2009, R2020): poder calorífico bruto, densidad relativa,
//! compresibilidad y contenido teórico de líquidos de un gas natural a partir de su composición
//! (§7), con el efecto del agua (§7.1 y Anexo C) y la fracción pesada C6+ (Anexo B, B.10).
//!
//! Las propiedades de cada componente son dato: la norma las toma de la edición vigente de GPA
//! 2145. La compresibilidad es la del método simple (Ec. 7); el riguroso, con segundos
//! coeficientes viriales, no está.

use crate::norm::{Cite, Cited, Norm};

const N: Norm = Norm::Mpms14_5;

/// Masa molar del agua y del aire seco, y constante de los gases en psia·ft³/(lbmol·°R)
/// (Anexo C.2 y Tabla A.1).
const M_WATER: f64 = 18.0153;
pub const M_AIR: f64 = 28.9625;
const R: f64 = 10.7316;
/// 60 °F en °R.
const T_BASE: f64 = 519.67;
/// Contenido de agua de un gas saturado (Anexo C.3, Ec. C.8 y C.9), de IGT RB 8.
const IGT: [f64; 6] = [
    25.367_942_27,
    7_170.427_479_64,
    389.529_390_6,
    15.976_662_11,
    7_737.376_319_61,
    483.287_781_05,
];
/// Temperaturas (°F) donde vale esa correlación, con error de hasta 1 % (nota de B.5).
pub const IGT_RANGE: (f64, f64) = (-40.0, 340.0);

/// Unidades y condiciones a las que están las propiedades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    /// Btu/ft³ a 14,696 psia y 60 °F, presiones en psia, ft³ de gas por galón de líquido.
    Usc,
    /// MJ/m³ a 101,325 kPa y 15 °C, presiones en kPa, m³ de gas por m³ de líquido.
    Si,
}

impl Units {
    /// Presión a la que están las propiedades.
    pub const fn standard_pressure(self) -> f64 {
        match self {
            Units::Usc => 14.696,
            Units::Si => 101.325,
        }
    }

    /// Presión de vapor del agua a la temperatura base, 60 °F o 15 °C (§7.1 y B.9).
    pub const fn water_vapor_pressure(self) -> f64 {
        match self {
            Units::Usc => 0.25640,
            Units::Si => 1.7058,
        }
    }

    /// Factor de suma del aire seco (B.1 y B.9).
    const fn b_air(self) -> f64 {
        match self {
            Units::Usc => 0.00537,
            Units::Si => 0.00206,
        }
    }

    /// El agua, sin poder calorífico: la que ya es vapor no lo aporta (§7.1).
    const fn water(self) -> Component {
        let (b, ratio) = match self {
            Units::Usc => (0.06510, 175.620),
            Units::Si => (0.02495, 1311.3),
        };
        Component {
            x: 0.0,
            hv: 0.0,
            g: 0.62202,
            b,
            ratio: Some(ratio),
        }
    }
}

/// Un componente del gas, con sus propiedades de GPA 2145.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Component {
    /// Fracción molar.
    pub x: f64,
    /// Poder calorífico bruto como gas ideal, por volumen.
    pub hv: f64,
    /// Densidad relativa como gas ideal.
    pub g: f64,
    /// Factor de suma.
    pub b: f64,
    /// Volumen de gas ideal por volumen de líquido.
    pub ratio: Option<f64>,
}

/// El agua que trae el gas; la composición siempre va en base seca.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Water {
    Dry,
    /// Saturado a las condiciones base (Ec. 3).
    SaturatedAtBase,
    /// Saturado a la temperatura (°F) y la presión (psia) de flujo (Anexo C.3).
    SaturatedAt {
        t: f64,
        p: f64,
    },
    /// Medida, en lb por millón de ft³.
    Pounds(f64),
    /// Fracción molar medida o pactada.
    Fraction(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Un dato que falta, no es un número o no puede ser negativo.
    Data,
    /// El agua no deja gas.
    Water,
    /// La temperatura está fuera de la correlación del agua.
    Temperature,
    /// Dato en unidades que no son las del cálculo.
    Units,
    /// La compresibilidad sale cero o negativa.
    Compressibility,
}

/// Contenido de agua, lb por millón de ft³, de un gas saturado a `t` °F y `p` psia (Ec. C.7).
/// Sin la corrección de la base de la Tabla C.3: los ejemplos B.5 y B.6 salen sin ella.
pub fn saturated_water(t: f64, p: f64) -> Result<f64, Problem> {
    if !(p.is_finite() && p > 0.0) {
        return Err(Problem::Data);
    }
    if !(t >= IGT_RANGE.0 && t <= IGT_RANGE.1) {
        return Err(Problem::Temperature);
    }
    let [k1, k2, k3, k4, k5, k6] = IGT;
    Ok((k1 - k2 / (t + k3)).exp() / p + (k4 - k5 / (t + k6)).exp())
}

/// Volumen (ft³ a `pb` psia y 60 °F) que ocupa como vapor el agua de un millón de ft³ de gas
/// (Ec. C.5).
fn water_volume(pounds: f64, pb: f64) -> f64 {
    pounds / M_WATER * R * T_BASE / pb
}

/// Fracción molar del agua a la presión base `pb`, y las lb por millón de ft³ si se usan.
pub fn water_fraction(u: Units, water: Water, pb: f64) -> Result<(f64, Option<f64>), Problem> {
    let (x, pounds) = match water {
        Water::Dry => (0.0, None),
        Water::SaturatedAtBase => (u.water_vapor_pressure() / pb, None),
        Water::Fraction(x) => (x, None),
        Water::Pounds(_) | Water::SaturatedAt { .. } if u == Units::Si => {
            return Err(Problem::Units);
        }
        Water::Pounds(w) => (water_volume(w, pb) / 1e6, Some(w)),
        Water::SaturatedAt { t, p } => {
            let w = saturated_water(t, p)?;
            (water_volume(w, pb) / 1e6, Some(w))
        }
    };
    if !(x.is_finite() && x >= 0.0) {
        Err(Problem::Data)
    } else if x >= 1.0 {
        Err(Problem::Water)
    } else {
        Ok((x, pounds))
    }
}

/// Propiedades del gas, sin redondear.
#[derive(Debug, Clone, PartialEq)]
pub struct Gas {
    /// Suma de las fracciones molares, en base seca.
    pub sum: f64,
    /// Fracción molar del agua y, si se usan, lb por millón de ft³.
    pub water: f64,
    pub pounds: Option<f64>,
    /// Poder calorífico ideal a la presión de las propiedades: seco (Ec. 1) y con el agua (Ec. 2).
    pub hv_dry: f64,
    pub hv_ideal: f64,
    /// Densidad relativa ideal y suma de factores, con el agua.
    pub g_ideal: f64,
    pub xb: f64,
    /// Compresibilidad del gas (Ec. 7) y del aire a la presión base.
    pub z: f64,
    pub z_air: f64,
    /// Densidad relativa real (Ec. 5).
    pub g: f64,
    /// Poder calorífico por volumen de gas real a la presión base.
    pub hv: f64,
    /// Contenido teórico de líquidos de cada componente por volumen de gas real (Ec. 10 y 12),
    /// galones por mil ft³ o m³ por mil m³, a la presión base; el del agua va aparte.
    pub liquids: Vec<Option<f64>>,
    pub liquid_water: f64,
}

impl Cited for Gas {
    fn cite(&self) -> Cite {
        N.at("§7")
    }
}

impl Gas {
    /// Suma de los líquidos de los componentes que traen su relación, con el agua. `None` si
    /// ninguno la trae.
    pub fn total_liquid(&self) -> Option<f64> {
        self.liquids
            .iter()
            .any(Option::is_some)
            .then(|| self.liquids.iter().flatten().sum::<f64>() + self.liquid_water)
    }
}

fn valid(c: &Component) -> bool {
    [c.x, c.hv, c.g, c.b]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0)
        && c.ratio.is_none_or(|r| r.is_finite() && r > 0.0)
}

/// Propiedades del gas a la presión base `pb` y 60 °F (15 °C en SI), con la composición en base
/// seca.
pub fn gas(u: Units, dry: &[Component], pb: f64, water: Water) -> Result<Gas, Problem> {
    let sum: f64 = dry.iter().map(|c| c.x).sum();
    if !dry.iter().all(valid) || sum <= 0.0 || !(pb.is_finite() && pb > 0.0) {
        return Err(Problem::Data);
    }
    let (xw, pounds) = water_fraction(u, water, pb)?;
    let w = u.water();
    let keep = 1.0 - xw;
    let hv_dry: f64 = dry.iter().map(|c| c.x * c.hv).sum();
    let g_ideal = keep * dry.iter().map(|c| c.x * c.g).sum::<f64>() + xw * w.g;
    let xb = keep * dry.iter().map(|c| c.x * c.b).sum::<f64>() + xw * w.b;
    let z = 1.0 - pb * xb * xb;
    if z <= 0.0 {
        return Err(Problem::Compressibility);
    }
    let z_air = 1.0 - pb * u.b_air().powi(2);
    let scale = pb / u.standard_pressure();
    let hv_ideal = keep * hv_dry;
    let liquid = |x: f64, ratio: f64| x * 1000.0 / ratio * scale / z;
    Ok(Gas {
        sum,
        water: xw,
        pounds,
        hv_dry,
        hv_ideal,
        g_ideal,
        xb,
        z,
        z_air,
        g: g_ideal * z_air / z,
        hv: hv_ideal / z * scale,
        liquids: dry
            .iter()
            .map(|c| c.ratio.map(|r| liquid(keep * c.x, r)))
            .collect(),
        liquid_water: w.ratio.map_or(0.0, |r| liquid(xw, r)),
    })
}

/// Junta varios componentes pesados en uno, como C6+ (B.10): promedio molar de cada propiedad, y
/// el volumen de líquido por la suma de los líquidos. `x` queda en la suma de las fracciones.
pub fn lump(parts: &[Component]) -> Result<Component, Problem> {
    let sum: f64 = parts.iter().map(|c| c.x).sum();
    if !parts.iter().all(valid) || sum <= 0.0 {
        return Err(Problem::Data);
    }
    let mean = |f: fn(&Component) -> f64| parts.iter().map(|c| c.x * f(c)).sum::<f64>() / sum;
    let ratio = parts
        .iter()
        .map(|c| c.ratio.map(|r| c.x / r))
        .sum::<Option<f64>>()
        .map(|liquid| sum / liquid);
    Ok(Component {
        x: sum,
        hv: mean(|c| c.hv),
        g: mean(|c| c.g),
        b: mean(|c| c.b),
        ratio,
    })
}

/// Sentido de la conversión de un poder calorífico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    DryToWet,
    WetToDry,
}

/// Factor que pasa un poder calorífico de seco a húmedo o al revés a la presión base `pb`
/// (Anexo C.1 y C.2). Con el agua en lb, la fracción es la de la Ec. C.6.
pub fn moisture_factor(
    u: Units,
    water: Water,
    pb: f64,
    direction: Direction,
) -> Result<f64, Problem> {
    if !(pb.is_finite() && pb > 0.0) {
        return Err(Problem::Data);
    }
    let (x, pounds) = water_fraction(u, water, pb)?;
    Ok(match (direction, pounds) {
        (Direction::DryToWet, None) => 1.0 - x,
        (Direction::DryToWet, Some(_)) => 1.0 / (1.0 + x),
        (Direction::WetToDry, _) => 1.0 / (1.0 - x),
    })
}
