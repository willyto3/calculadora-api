//! API MPMS 2.2A (2.ª ed., 2019): aforo de tanques verticales por el método de encintado.
//!
//! Lo que cubre, con las unidades de la norma (ft, in, °F, bbl):
//!
//! - Intervalo de recalibración con el corrimiento de volumen entre dos tablas (Anexo A).
//! - Corrección de la cinta de trabajo con la cinta maestra (§19.3 y B.1.1 a B.1.2).
//! - Circunferencia medida por fuera → interior sin carga: cinta, salto de la cinta en platinas o
//!   traslapos, columna de líquido y espesor (§19.3 a §19.6 y B.1.3 a B.1.5), y la misma
//!   circunferencia con el anillo lleno (B.1.6).
//! - Volumen por pulgada de cada anillo y su aumento por la columna de líquido (§19.6 y B.1.7 a
//!   B.1.8).
//! - Temperatura de la lámina (Anexo D) e inclinación del tanque (§19.8).
//!
//! No cubre accesorios internos, fondo, techo flotante ni la tabla de capacidad completa.
//!
//! Redondeo: cada corrección va a 0,0001 ft y cada volumen por pulgada a 0,0001 bbl, y con
//! esos valores se suma, como en el Anexo B.

use crate::norm::{Cite, Cited, Norm, NormError, Reason};
use std::f64::consts::PI;

const N: Norm = Norm::Mpms2_2A;

/// Coeficiente de dilatación del acero de la cinta, por °F (§19.3).
pub const TAPE_EXPANSION_F: f64 = 0.000_006_45;
/// Módulo de elasticidad del acero, psi (B.1.4).
pub const STEEL_MODULUS_PSI: f64 = 29_000_000.0;
/// Peso del agua por unidad de volumen, lb/ft³ (B.1.4).
pub const WATER_LB_FT3: f64 = 62.3;
/// Pulgadas cúbicas por barril (B.1.7).
pub const IN3_PER_BBL: f64 = 9702.0;

fn pos(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

fn nonneg(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}

/// Redondeo a 0,0001 (ft o bbl/in), como en el Anexo B.
pub fn round4(x: f64) -> f64 {
    N.round(x, 1e-4)
}

// ---------------------------------------------------------------------------------------------
// Anexo A: intervalo de recalibración
// ---------------------------------------------------------------------------------------------

/// Corrimiento de volumen e intervalo hasta la próxima calibración.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recalibration {
    /// Volumen de la zona uniforme en la tabla anterior y en la nueva.
    pub previous: f64,
    pub new: f64,
    /// Corrimiento en %, sin redondear.
    pub shift: f64,
    /// Corrimiento en %, a 0,001 %, con el que entra a la Tabla A.1.
    pub shift_reported: f64,
    /// Años que da la cuenta de la Tabla A.1 antes de aplicar los límites de 5 y 25.
    pub raw_years: f64,
    /// Años hasta la próxima calibración.
    pub years: u32,
}

impl Cited for Recalibration {
    fn cite(&self) -> Cite {
        N.at("Anexo A, A.2.5 y A.2.6")
    }
}

/// Intervalo de recalibración (A.2.5 y Tabla A.1) con los volúmenes a dos niveles de la zona
/// uniforme: `l` el bajo y `h` el alto; 1 la tabla anterior y 2 la nueva, ambas llevadas a la
/// misma temperatura de lámina.
///
/// La Tabla A.1 habla del corrimiento sin decir qué hacer si es negativo: se usa su valor
/// absoluto (supuesto). Como en la Tabla A.2, entra redondeado a 0,001 %.
pub fn recalibration(vl1: f64, vh1: f64, vl2: f64, vh2: f64) -> Result<Recalibration, NormError> {
    if ![vl1, vh1, vl2, vh2].iter().all(|x| nonneg(*x)) || vh1 <= vl1 || vh2 <= vl2 {
        return Err(N.at("§A.2.5").error(Reason::Invalid));
    }
    let (previous, new) = (vh1 - vl1, vh2 - vl2);
    let shift = (new - previous) / previous * 100.0;
    let shift_reported = N.round(shift, 1e-3);
    let s = shift_reported.abs();
    let raw_years = 30.0 - 16_666.7 * s / 100.0;
    let years = if s <= 0.030 {
        25
    } else if s >= 0.150 {
        5
    } else {
        N.round(raw_years, 1.0).clamp(5.0, 25.0) as u32
    };
    Ok(Recalibration {
        previous,
        new,
        shift,
        shift_reported,
        raw_years,
        years,
    })
}

// ---------------------------------------------------------------------------------------------
// Circunferencias
// ---------------------------------------------------------------------------------------------

/// Corrección de la cinta de trabajo con la maestra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TapeCorrection {
    /// Medida con la maestra, corregida por su certificado, a la temperatura del certificado, ft.
    pub master_certified: f64,
    /// Factor de temperatura de la maestra (Ec. 1).
    pub factor: f64,
    /// Medida con la maestra a 60 °F, ft.
    pub master_60: f64,
    /// Lo que se resta a cada circunferencia medida con la cinta de trabajo, ft (a 0,0001).
    pub correction: f64,
}

impl Cited for TapeCorrection {
    fn cite(&self) -> Cite {
        N.at("§19.3 y Anexo B.1.1 a B.1.2")
    }
}

/// Corrección de la cinta de trabajo: la misma circunferencia medida con la de trabajo y con la
/// maestra; `per_100` es el largo real de la maestra por cada 100 ft según su certificado y
/// `t_cal` la temperatura del certificado (68 °F normalmente).
pub fn tape_correction(
    working: f64,
    master: f64,
    per_100: f64,
    t_cal: f64,
) -> Result<TapeCorrection, NormError> {
    if !pos(working) || !pos(master) || !pos(per_100) || !t_cal.is_finite() {
        return Err(N.at("§19.3").error(Reason::Invalid));
    }
    let master_certified = master * per_100 / 100.0;
    let factor = 1.0 + (60.0 - t_cal) * TAPE_EXPANSION_F;
    let master_60 = master_certified * factor;
    Ok(TapeCorrection {
        master_certified,
        factor,
        master_60,
        correction: round4(working - master_60),
    })
}

/// Lo que separa la cinta de la lámina.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TapeRise {
    /// Junta a tope sin platina: la cinta toca la lámina en todo el recorrido.
    None,
    /// Platinas u otros salientes (Ec. 3): cuántos, espesor y ancho, in.
    ButtStrap { count: f64, rise: f64, width: f64 },
    /// Traslapos (Ec. 5): cuántos y espesor de la lámina, in.
    LapJoint { count: f64, rise: f64 },
}

/// Deducción por el salto de la cinta, ft, con el diámetro nominal en in (Ec. 3 y 5).
pub fn tape_rise(rise: TapeRise, diameter_in: f64) -> Result<f64, NormError> {
    let invalid = N.at("§19.5").error(Reason::Invalid);
    if !pos(diameter_in) {
        return Err(invalid);
    }
    let d = diameter_in;
    let inches = match rise {
        TapeRise::None => 0.0,
        TapeRise::ButtStrap { count, rise, width } => {
            if !nonneg(count) || !nonneg(rise) || !nonneg(width) {
                return Err(invalid);
            }
            2.0 * count * rise * width / d + 8.0 * count * rise / 3.0 * (rise / d).sqrt()
        }
        TapeRise::LapJoint { count, rise } => {
            if !nonneg(count) || !nonneg(rise) {
                return Err(invalid);
            }
            4.0 * count * rise / 3.0 * (rise / (2.0 * d)).sqrt()
        }
    };
    Ok(inches / 12.0)
}

/// Estiramiento de la circunferencia por la columna de líquido, ft (Ec. 6): `g` densidad
/// relativa, `h` altura de líquido sobre la medida en ft, `c` circunferencia en ft y `t` espesor
/// en in.
pub fn head_stretch(g: f64, h: f64, c: f64, t: f64) -> f64 {
    WATER_LB_FT3 * g * h * c * c / (24.0 * PI * STEEL_MODULUS_PSI * t)
}

/// Datos de una circunferencia medida por fuera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strapped {
    /// Circunferencia medida con la cinta de trabajo, ft.
    pub measured: f64,
    /// Corrección de la cinta de trabajo, ft (se resta).
    pub tape: f64,
    pub rise: TapeRise,
    /// Diámetro nominal del tanque, in. Hace falta solo con salto de cinta.
    pub diameter: Option<f64>,
    /// Líquido dentro al medir: densidad relativa y altura sobre la medida, ft.
    pub liquid: Option<(f64, f64)>,
    /// Espesor de la lámina, in.
    pub thickness: f64,
    /// Líquido que se guardará: densidad relativa y altura sobre la medida con el anillo lleno, ft.
    pub service: Option<(f64, f64)>,
}

/// Circunferencia corregida; las correcciones ya redondeadas a 0,0001 ft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corrected {
    /// Medida menos la corrección de la cinta.
    pub taped: f64,
    pub rise: f64,
    pub head: f64,
    pub plate: f64,
    /// Interior, sin carga de líquido, ft.
    pub internal: f64,
    /// Estiramiento con el anillo lleno e interior en esa condición, ft.
    pub full: Option<(f64, f64)>,
}

impl Cited for Corrected {
    fn cite(&self) -> Cite {
        N.at("§19.3 a §19.6 y Anexo B.1.3 a B.1.6")
    }
}

/// Lleva una circunferencia medida por fuera a la interior sin carga (Tabla B.2) y, si se da el
/// líquido de servicio, a la del anillo lleno (B.1.6). Error si un dato no sirve o si las
/// correcciones pasan de la medida.
pub fn correct_circumference(x: &Strapped) -> Result<Corrected, NormError> {
    let invalid = |section| N.at(section).error(Reason::Invalid);
    let taped = x.measured - x.tape;
    if !pos(x.measured) || !x.tape.is_finite() || !pos(taped) {
        return Err(invalid("§19.3"));
    }
    if !pos(x.thickness) {
        return Err(invalid("§19.4"));
    }
    let rise = match (x.rise, x.diameter) {
        (TapeRise::None, _) => 0.0,
        (r, Some(d)) => round4(tape_rise(r, d)?),
        (_, None) => return Err(N.at("§19.5").error(Reason::Missing)),
    };
    let head = match x.liquid {
        None => 0.0,
        Some((g, h)) if nonneg(g) && nonneg(h) => round4(head_stretch(g, h, taped, x.thickness)),
        _ => return Err(invalid("§19.6")),
    };
    let plate = round4(PI * x.thickness / 6.0);
    let internal = taped - rise - head - plate;
    if !pos(internal) {
        return Err(invalid("§19.3 a §19.6"));
    }
    let full = match x.service {
        None => None,
        Some((g, h)) if nonneg(g) && nonneg(h) => {
            let s = round4(head_stretch(g, h, internal, x.thickness));
            Some((s, internal + s))
        }
        _ => return Err(invalid("§19.6")),
    };
    Ok(Corrected {
        taped,
        rise,
        head,
        plate,
        internal,
        full,
    })
}

// ---------------------------------------------------------------------------------------------
// Anillos
// ---------------------------------------------------------------------------------------------

/// Un anillo: circunferencia interior media con el anillo lleno (ft), espesor (in) y alto (in).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub circumference: f64,
    pub thickness: f64,
    pub height: f64,
}

/// Volumen de un anillo, sin accesorios internos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingVolume {
    /// Radio interior, in.
    pub radius: f64,
    /// Volumen por pulgada con el anillo lleno, bbl/in (a 0,0001).
    pub per_inch: f64,
    /// Lo que crece este anillo por cada pulgada de líquido encima, bbl/in (a 0,0001). En el
    /// último es cero: no hay anillo encima (B.1.8).
    pub growth: f64,
    /// Lo que crecen los anillos de abajo por cada pulgada de líquido en este, bbl/in.
    pub below: f64,
    /// Volumen por pulgada con el crecimiento de los de abajo, bbl/in.
    pub net: f64,
    /// Volumen del anillo, bbl.
    pub volume: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    /// Diámetro interior medio, ft, con el que se calcula el crecimiento.
    pub diameter: f64,
    pub rings: Vec<RingVolume>,
    /// Volumen de todos los anillos, bbl, sin accesorios, fondo ni techo.
    pub volume: f64,
}

impl Cited for Shell {
    fn cite(&self) -> Cite {
        N.at("§19.6, Ec. 7, y Anexo B.1.7 a B.1.8")
    }
}

/// Volumen por pulgada de cada anillo, de abajo hacia arriba, con la densidad relativa del
/// líquido que se guardará. El diámetro medio sale del promedio de las circunferencias, como en
/// B.1.8.
pub fn shell(rings: &[Ring], g: f64) -> Result<Shell, NormError> {
    if rings.is_empty() {
        return Err(N.at("§B.1.7").error(Reason::at_least(0, 1)));
    }
    if !nonneg(g) {
        return Err(N.at("§19.6").error(Reason::Invalid));
    }
    if !rings
        .iter()
        .all(|r| pos(r.circumference) && pos(r.thickness) && pos(r.height))
    {
        return Err(N.at("§B.1.7").error(Reason::Invalid));
    }
    let mean = rings.iter().map(|r| r.circumference).sum::<f64>() / rings.len() as f64;
    let diameter = mean / PI;
    let k = PI * WATER_LB_FT3 * g * diameter.powi(3) / (4.0 * STEEL_MODULUS_PSI);
    let mut below = 0.0;
    let mut out = Vec::with_capacity(rings.len());
    for (i, r) in rings.iter().enumerate() {
        let radius = r.circumference * 12.0 / (2.0 * PI);
        let per_inch = round4(PI * radius * radius / IN3_PER_BBL);
        let growth = if i + 1 < rings.len() {
            round4(k * r.height / r.thickness / IN3_PER_BBL)
        } else {
            0.0
        };
        let net = per_inch + below;
        out.push(RingVolume {
            radius,
            per_inch,
            growth,
            below,
            net,
            volume: net * r.height,
        });
        below += growth;
    }
    Ok(Shell {
        diameter,
        volume: out.iter().map(|r| r.volume).sum(),
        rings: out,
    })
}

// ---------------------------------------------------------------------------------------------
// Temperatura de la lámina e inclinación
// ---------------------------------------------------------------------------------------------

/// Temperatura de la lámina, °F: la del líquido si el tanque está aislado; si no, siete partes
/// de líquido y una de ambiente (Ec. 9 y Anexo D.2).
pub fn shell_temperature(liquid: f64, ambient: Option<f64>) -> f64 {
    match ambient {
        Some(a) => (7.0 * liquid + a) / 8.0,
        None => liquid,
    }
}

/// Factor por la temperatura de la lámina (Ec. 8 y D.4), acero de bajo carbono.
pub fn shell_factor(ts: f64) -> f64 {
    let dt = ts - 60.0;
    1.0 + 12.4e-6 * dt + 4.0e-9 * dt * dt
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShellTemperature {
    /// Temperatura de la lámina y su factor, para la condición pedida.
    pub ts: f64,
    pub factor: f64,
    /// Temperatura y factor que la tabla ya trae puestos, si no está a 60 °F.
    pub table: Option<(f64, f64)>,
    /// Volumen de la tabla llevado a 60 °F.
    pub volume_60: f64,
    pub volume: f64,
}

impl Cited for ShellTemperature {
    fn cite(&self) -> Cite {
        N.at("§19.7 y Anexo D")
    }
}

/// Volumen de una tabla llevado a la temperatura de operación (D.3). `ambient` vacío = tanque
/// aislado. `table_liquid` es la temperatura de líquido con la que se hizo la tabla, si no está a
/// 60 °F (D.3, caso 2).
pub fn shell_correction(
    volume: f64,
    liquid: f64,
    ambient: Option<f64>,
    table_liquid: Option<f64>,
) -> Result<ShellTemperature, NormError> {
    let finite = [Some(liquid), ambient, table_liquid]
        .iter()
        .flatten()
        .all(|x| x.is_finite() && *x > -459.67);
    if !nonneg(volume) || !finite {
        return Err(N.at("§19.7 y Anexo D").error(Reason::Invalid));
    }
    let ts = shell_temperature(liquid, ambient);
    let factor = shell_factor(ts);
    let table = table_liquid.map(|t| {
        let s = shell_temperature(t, ambient);
        (s, shell_factor(s))
    });
    let volume_60 = volume / table.map_or(1.0, |(_, k)| k);
    Ok(ShellTemperature {
        ts,
        factor,
        table,
        volume_60,
        volume: volume_60 * factor,
    })
}

/// Corrección de volumen por inclinación, % (Ec. 10), con la inclinación en ft por cada 100 ft de
/// altura. La norma deja despreciarla por debajo de 1 en 70.
pub fn tilt_percent(per_100: f64) -> Result<f64, NormError> {
    if !nonneg(per_100) {
        return Err(N.at("§19.8").error(Reason::Invalid));
    }
    let m = per_100 / 100.0;
    Ok(100.0 * ((1.0 + m * m).sqrt() - 1.0))
}

/// ¿La inclinación llega a 1 en 70, desde donde §19.8 pide corregir la tabla?
pub fn tilt_applies(per_100: f64) -> bool {
    per_100 / 100.0 >= 1.0 / 70.0
}
