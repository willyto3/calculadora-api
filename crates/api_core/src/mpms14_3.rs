//! API MPMS 14.3 (AGA 3): caudal por una placa de orificio concéntrica con tomas en las bridas,
//! para gas natural y líquidos. El cálculo sigue los procedimientos de 14.3.4 (2019) §5.2 y §5.3,
//! las propiedades del gas 14.3.3 (2013, R2021) §4 y §6, y la incertidumbre 14.3.1 (2012,
//! R2017) §12.
//!
//! La norma pide doble precisión y no redondear ningún intermedio, solo el caudal (14.3.4
//! §5.3.7), y acepta diferencias de hasta 0,005 % (50 ppm) contra sus casos de prueba (§5.4).
//! Las compresibilidades del gas son dato: la norma las toma de MPMS 14.2 (AGA 8).

use crate::norm::{Cite, Cited, Norm};

const N: Norm = Norm::Mpms14_3;

/// Tolerancia del coeficiente de descarga entre dos vueltas (14.3.4 §5.2.2.10, paso 5).
const CD_TOLERANCE: f64 = 0.000_005;
/// Reynolds de referencia de la vuelta (14.3.4 §5.2.2.5, paso 6): por debajo, el coeficiente
/// queda fuera de la incertidumbre de la norma (§5.2.2, f).
pub const RE_MIN: f64 = 4000.0;
/// Relación de presiones, x1, hasta donde vale el factor de expansión (14.3.3 Ec. 33).
pub const X1_MAX: f64 = 0.25;
/// Relación de diámetros cubierta por la norma (14.3.3 §5.3).
pub const BETA_RANGE: (f64, f64) = (0.1, 0.75);
/// Diámetro mínimo del orificio, in (14.3.3 §5.3).
pub const BORE_MIN_IN: f64 = 0.45;
/// Condiciones base de referencia: 14,73 psia y 60 °F (14.3.3 §3.3.4).
pub const REF_P_PSIA: f64 = 14.73;
pub const REF_T_F: f64 = 60.0;
/// Compresibilidad del aire a las condiciones base de referencia (14.3.3 §6.2).
pub const Z_AIR: f64 = 0.999_590;
/// Exponente isentrópico y viscosidad (cP) que la norma recomienda para gas natural (14.3.4
/// §5.3.5 y §5.3.6).
pub const GAS_K: f64 = 1.3;
pub const GAS_VISCOSITY: f64 = 0.010_268;

/// Unidades de los datos, con las constantes de la Tabla 10 de 14.3.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    /// in, psia, in H₂O a 60 °F, °F, lbm/ft³, cP; resultados en lbm/h y ft³/h.
    Usc,
    /// m, Pa, °C, kg/m³, Pa·s; resultados en kg/s y m³/s.
    Si,
}

struct Constants {
    /// Flujo por el orificio.
    n1: f64,
    /// Número de Reynolds.
    n2: f64,
    /// Factor de expansión: presión diferencial por unidad de presión.
    n3: f64,
    /// Una pulgada en la unidad de los diámetros.
    n4: f64,
    /// Cero absoluto.
    n5: f64,
    /// Temperatura de referencia de los diámetros, 68 °F o 20 °C.
    tr: f64,
    /// Constante universal de los gases.
    r: f64,
}

/// Masa molar del aire seco (14.3.4 Tabla 10).
const M_AIR: f64 = 28.9625;

impl Units {
    const fn constants(self) -> Constants {
        match self {
            Units::Usc => Constants {
                n1: 359.073,
                n2: 6.316,
                n3: 27.7072,
                n4: 1.0,
                n5: 459.67,
                tr: 68.0,
                r: 10.7316,
            },
            Units::Si => Constants {
                n1: 1.11072,
                n2: 1.27324,
                n3: 1.0,
                n4: 0.0254,
                n5: 273.15,
                tr: 20.0,
                r: 8314.51,
            },
        }
    }
}

/// Materiales de la placa y del tubo que ofrece la app (14.3.4 Tabla 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Ss304,
    Ss316,
    Monel,
    CarbonSteel,
}

impl Material {
    /// Coeficiente lineal de dilatación, 1/°F o 1/°C.
    pub const fn alpha(self, u: Units) -> f64 {
        let (f, c) = match self {
            Material::Ss304 => (9.61e-6, 1.73e-5),
            Material::Ss316 => (8.89e-6, 1.60e-5),
            Material::Monel => (7.72e-6, 1.39e-5),
            Material::CarbonSteel => (6.20e-6, 1.12e-5),
        };
        match u {
            Units::Usc => f,
            Units::Si => c,
        }
    }
}

/// Dónde se mide la presión estática, absoluta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pressure {
    /// En la toma de aguas arriba.
    Upstream(f64),
    /// En la toma de aguas abajo.
    Downstream(f64),
}

/// Lo que se mide en el tubo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meter {
    pub units: Units,
    /// Diámetro del orificio y diámetro interior del tubo a 68 °F (20 °C).
    pub bore: f64,
    pub tube: f64,
    pub plate_material: Material,
    pub tube_material: Material,
    /// Presión diferencial.
    pub dp: f64,
    pub pressure: Pressure,
    /// Temperatura del fluido.
    pub t: f64,
    /// Viscosidad absoluta.
    pub viscosity: f64,
    /// Exponente isentrópico del gas; `None` si es un líquido (incompresible).
    pub k: Option<f64>,
}

/// Densidad del fluido a las condiciones de flujo, en la toma de aguas arriba.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Density {
    Known(f64),
    /// Gas con su densidad relativa real a 14,73 psia y 60 °F (14.3.3 §6.5.4).
    RealGas(Gas),
}

/// Gas natural descrito por su densidad relativa real y sus compresibilidades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gas {
    /// Densidad relativa real (Gr) a las condiciones base de referencia.
    pub gr: f64,
    /// Compresibilidad a las condiciones base de referencia (Zs).
    pub zs: f64,
    /// Compresibilidad a las condiciones de flujo (Zf1).
    pub zf: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Un dato que falta, no es un número o debe ser mayor que cero.
    Data,
    /// El orificio no puede ser igual o mayor que el tubo.
    Bore,
    /// La presión diferencial llega al límite del factor de expansión (x1 < 0,25).
    Expansion,
}

/// Resultado del cálculo, sin redondear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flow {
    /// Diámetros a la temperatura de flujo.
    pub bore: f64,
    pub tube: f64,
    pub beta: f64,
    /// Factor de velocidad de aproximación.
    pub ev: f64,
    /// Presión en la toma de aguas arriba y relación de presiones.
    pub p1: f64,
    pub x1: f64,
    /// Factor de expansión: 1 si es un líquido.
    pub y1: f64,
    /// Densidad a las condiciones de flujo.
    pub density: f64,
    /// Coeficiente de descarga al Reynolds del tubo y vueltas que tomó.
    pub cd: f64,
    pub iterations: u32,
    pub reynolds: f64,
    /// Caudal másico: lbm/h o kg/s.
    pub mass: f64,
    /// Caudal volumétrico a las condiciones de flujo: ft³/h o m³/s.
    pub volume: f64,
}

impl Flow {
    /// Caudal volumétrico a unas condiciones base donde la densidad es `base_density` (14.3.4
    /// §5.2.2.13).
    pub fn at_base(&self, base_density: f64) -> f64 {
        self.mass / base_density
    }
}

impl Cited for Flow {
    fn cite(&self) -> Cite {
        N.at("§5.2")
    }
}

fn positive(xs: &[f64]) -> bool {
    xs.iter().all(|x| x.is_finite() && *x > 0.0)
}

impl Gas {
    /// Densidad relativa ideal (14.3.4 §5.3.1, paso 3).
    pub fn ideal(&self) -> f64 {
        self.gr * self.zs / Z_AIR
    }

    /// Densidad a la presión absoluta `p`, la temperatura `t` y la compresibilidad `z` (14.3.4
    /// §5.3.1, paso 5, y §5.3.3).
    pub fn density(&self, u: Units, p: f64, t: f64, z: f64) -> f64 {
        let c = u.constants();
        p * self.ideal() * M_AIR / (z * c.r * (t + c.n5))
    }

    /// Densidad a las condiciones base de referencia, 14,73 psia y 60 °F.
    pub fn reference_density(&self, u: Units) -> f64 {
        let (p, t) = reference(u);
        self.density(u, p, t, self.zs)
    }
}

/// 14,73 psia y 60 °F en las unidades de los datos.
pub fn reference(u: Units) -> (f64, f64) {
    match u {
        Units::Usc => (REF_P_PSIA, REF_T_F),
        Units::Si => (REF_P_PSIA * PA_PER_PSI, (REF_T_F - 32.0) / 1.8),
    }
}

/// Pascales en una psi: 0,45359237 kg · 9,80665 m/s² / (0,0254 m)².
pub const PA_PER_PSI: f64 = 0.453_592_37 * 9.806_65 / (0.0254 * 0.0254);

/// Las cinco constantes del coeficiente de descarga, a Reynolds 4000 (14.3.4 §5.2.2.5).
fn cd_constants(beta: f64, tube: f64, n4: f64) -> [f64; 5] {
    let l = n4 / tube;
    let m2 = 2.0 * l / (1.0 - beta);
    let b4 = beta.powi(4);
    let up = (0.0433 + 0.0712 * (-8.5 * l).exp() - 0.1145 * (-6.0 * l).exp()) * b4 / (1.0 - b4);
    let down = -0.0116 * (m2 - 0.52 * m2.powf(1.3)) * beta.powf(1.1);
    let m1 = (2.8 - tube / n4).max(0.0);
    let a = (4.75 * beta).powf(0.8);
    let c = 250f64.powf(0.35);
    [
        0.5961 + 0.0291 * beta * beta - 0.2290 * beta.powi(8)
            + up
            + down
            + 0.003 * (1.0 - beta) * m1,
        0.000511 * (250.0 * beta).powf(0.7),
        0.0210 * b4 * c,
        0.0049 * b4 * a * c,
        -(0.23 * up + 0.14 * down) * a,
    ]
}

/// Coeficiente de descarga que corresponde al caudal, por el método de la norma (14.3.4
/// §5.2.2.10). `fi` es el factor de flujo de la iteración.
fn discharge(k: [f64; 5], fi: f64) -> (f64, u32) {
    let mut cd = k[0];
    let mut n = 0;
    loop {
        n += 1;
        let x = fi / cd;
        let (p35, p80) = (x.powf(0.35), x.powf(0.8));
        let fc = k[0] + (k[1] * p35 + k[2] + k[3] * p80) * p35 + k[4] * p80;
        let dc = (0.7 * k[1] * p35 + 0.35 * k[2] + 1.15 * k[3] * p80) * p35 + 0.8 * k[4] * p80;
        let delta = (cd - fc) / (1.0 + dc / cd);
        cd -= delta;
        if delta.abs() < CD_TOLERANCE || n == 50 {
            return (cd, n);
        }
    }
}

/// Caudal por la placa de orificio (14.3.4 §5.2.2).
pub fn flow(m: &Meter, density: Density) -> Result<Flow, Problem> {
    let c = m.units.constants();
    let (Pressure::Upstream(p) | Pressure::Downstream(p)) = m.pressure;
    if !positive(&[
        m.bore,
        m.tube,
        m.dp,
        p,
        m.viscosity,
        m.t + c.n5,
        m.k.unwrap_or(1.0),
    ]) {
        return Err(Problem::Data);
    }
    if m.bore >= m.tube {
        return Err(Problem::Bore);
    }
    let d = m.bore * (1.0 + m.plate_material.alpha(m.units) * (m.t - c.tr));
    let tube = m.tube * (1.0 + m.tube_material.alpha(m.units) * (m.t - c.tr));
    let beta = d / tube;
    let p1 = match m.pressure {
        Pressure::Upstream(p) => p,
        Pressure::Downstream(p) => p + m.dp / c.n3,
    };
    let x1 = m.dp / (c.n3 * p1);
    let b4 = beta.powi(4);
    let y1 = match m.k {
        Some(_) if x1 >= X1_MAX => return Err(Problem::Expansion),
        Some(k) => {
            1.0 - (0.3625 + 0.1027 * b4 + 1.1320 * beta.powi(8)) * (1.0 - (1.0 - x1).powf(1.0 / k))
        }
        // Un líquido no se expande, pero su presión diferencial no puede pasar de la estática.
        None if x1 >= 1.0 => return Err(Problem::Expansion),
        None => 1.0,
    };
    let rho = match density {
        Density::Known(x) => x,
        Density::RealGas(g) => {
            if !positive(&[g.gr, g.zs, g.zf]) {
                return Err(Problem::Data);
            }
            g.density(m.units, p1, m.t, g.zf)
        }
    };
    if !positive(&[rho]) {
        return Err(Problem::Data);
    }
    let ev = 1.0 / (1.0 - b4).sqrt();
    let base = c.n1 * ev * y1 * d * d;
    let fic = RE_MIN * tube * m.viscosity / (c.n2 * base);
    let fip = (rho * m.dp).sqrt();
    let fi = if fic < 1000.0 * fip {
        fic / fip
    } else {
        1000.0
    };
    let (cd, iterations) = discharge(cd_constants(beta, tube, c.n4), fi);
    let mass = base * cd * fip;
    Ok(Flow {
        bore: d,
        tube,
        beta,
        ev,
        p1,
        x1,
        y1,
        density: rho,
        cd,
        iterations,
        reynolds: c.n2 * mass / (m.viscosity * tube),
        mass,
        volume: mass / rho,
    })
}

/// Volumen de las condiciones base de referencia a otras condiciones base (14.3.3 Ec. 10).
/// Presiones absolutas y temperaturas en las unidades de los datos.
pub fn to_base(u: Units, qv: f64, pb: f64, tb: f64, zb: f64, zs: f64) -> f64 {
    let c = u.constants();
    let (ps, ts) = reference(u);
    qv * (ps / pb) * ((tb + c.n5) / (ts + c.n5)) * (zb / zs)
}

/// Incertidumbres (± %, 95 %) de lo que entra en el caudal (14.3.1 §12).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertainties {
    pub bore: f64,
    pub tube: f64,
    pub dp: f64,
    pub density: DensityUncertainty,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DensityUncertainty {
    /// De la densidad misma, medida o calculada (§12.5.1).
    Direct(f64),
    /// De lo que da la densidad del gas (§12.5.2).
    Gas {
        pressure: f64,
        z: f64,
        temperature: f64,
        relative_density: f64,
    },
}

/// Un término de la incertidumbre: lo que aporta cada variable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Term {
    /// Incertidumbre de la variable, ± %.
    pub u: f64,
    /// Coeficiente de sensibilidad.
    pub s: f64,
}

impl Term {
    /// Aporte al cuadrado.
    pub fn square(&self) -> f64 {
        (self.u * self.s).powi(2)
    }
}

/// Incertidumbre del caudal y sus términos.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowUncertainty {
    /// ± % del caudal másico, 95 %.
    pub total: f64,
    pub cd: Term,
    /// `None` si es un líquido.
    pub y: Option<Term>,
    pub bore: Term,
    pub tube: Term,
    pub dp: Term,
    /// Uno (la densidad) o cuatro (presión, compresibilidad, temperatura y densidad relativa).
    pub density: Vec<Term>,
}

impl Cited for FlowUncertainty {
    fn cite(&self) -> Cite {
        Norm::Mpms14_3.at("§12")
    }
}

/// Incertidumbre del coeficiente de descarga, ± % (14.3.1 §12.4.1, Ec. 36 a 38). Sin Reynolds,
/// la del Reynolds infinito.
pub fn cd_uncertainty(beta: f64, reynolds: Option<f64>) -> f64 {
    let infinite = if beta > 0.175 {
        0.5600 - 0.2550 * beta + 1.9316 * beta.powi(8)
    } else {
        0.7000 - 1.0550 * beta
    };
    let ratio = reynolds.map_or(1.0, |re| 1.0 + 0.7895 * (RE_MIN / re).powf(0.8));
    infinite * ratio
}

/// Incertidumbre del caudal (14.3.1 §12.3.1, con los términos del diámetro del orificio juntos
/// como en §12.5). `x1` es la relación de presiones de un gas; `None` si es un líquido.
pub fn uncertainty(
    beta: f64,
    reynolds: Option<f64>,
    x1: Option<f64>,
    u: &Uncertainties,
) -> Result<FlowUncertainty, Problem> {
    let mut all = vec![u.bore, u.tube, u.dp];
    match u.density {
        DensityUncertainty::Direct(x) => all.push(x),
        DensityUncertainty::Gas {
            pressure,
            z,
            temperature,
            relative_density,
        } => all.extend([pressure, z, temperature, relative_density]),
    }
    if !all.iter().all(|x| x.is_finite() && *x >= 0.0)
        || !(beta > 0.0 && beta < 1.0)
        || reynolds.is_some_and(|re| !(re.is_finite() && re > 0.0))
    {
        return Err(Problem::Data);
    }
    if x1.is_some_and(|x| !(x > 0.0 && x < X1_MAX)) {
        return Err(Problem::Expansion);
    }
    let b4 = beta.powi(4);
    let t = |u: f64, s: f64| Term { u, s };
    let cd = t(cd_uncertainty(beta, reynolds), 1.0);
    let y = x1.map(|x| t(2.6 * x, 1.0));
    let bore = t(u.bore, 2.0 / (1.0 - b4));
    let tube = t(u.tube, -2.0 * b4 / (1.0 - b4));
    let dp = t(u.dp, 0.5);
    let density = match u.density {
        DensityUncertainty::Direct(x) => vec![t(x, 0.5)],
        DensityUncertainty::Gas {
            pressure,
            z,
            temperature,
            relative_density,
        } => vec![
            t(pressure, 0.5),
            t(z, -0.5),
            t(temperature, -0.5),
            t(relative_density, 0.5),
        ],
    };
    let sum: f64 = [cd, bore, tube, dp]
        .iter()
        .chain(&y)
        .chain(&density)
        .map(Term::square)
        .sum();
    Ok(FlowUncertainty {
        total: sum.sqrt(),
        cd,
        y,
        bore,
        tube,
        dp,
        density,
    })
}
