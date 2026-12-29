//! Las normas del núcleo en un solo lugar: su nombre con la edición, la regla de redondeo de
//! cada una, la cita (norma y sección) de cada resultado y el error común ([`NormError`]), que
//! dice el motivo y la sección. Los módulos de MPMS 11.1, 11.3, 11.4.1, 11.5, 12.1.1 y 12.2 dan
//! [`OutOfRange`], que se convierte en él con su cita.
//!
//! Reglas de redondeo:
//! - API MPMS 11.1-2004 §11.1.5.4: la mitad exacta va al par (25,05 → 25,0).
//! - API MPMS 11.4.1 (Tabla 2), 11.5 (§5.2), 12.1.1 (§6.2) y 12.2 (§6.2.2): la mitad sube
//!   («5 o más sube»), en un solo paso.
//! - ASTM D1298-24 §11 reporta con MPMS 11.1, así que sigue su regla. D4052 §14 cuenta cifras
//!   significativas, con la mitad hacia arriba (decisión del 24 dic 2026); eso lo hace la
//!   interfaz.
//! - MPMS 11.3.3 §5.2: de cinco a nueve, sube, en un solo paso. MPMS 11.3.4 no lo dice para una
//!   mitad: se toma la de 11.1, de la que es una aplicación especial (supuesto).
//! - MPMS 2.2A da los decimales en sus ejemplos (Anexos A y B) sin decir cómo redondear una
//!   mitad: sube (supuesto). MPMS 14.3, 14.5, 16.2, 18.2, 19.1 y 23.1
//!   tampoco lo dicen: sube (supuesto).
//!
//! Las funciones de redondeo de cada módulo siguen existiendo; [`Norm::round`] es la puerta
//! única que dice cuál aplica, y da exactamente los mismos números.

use crate::mpms11_1::{self, OutOfRange, RangeError};
use crate::mpms11_5;
use std::fmt;

/// Norma, con la edición que implementa el núcleo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Norm {
    Mpms2_2A,
    D1298,
    D4052,
    Mpms11_1,
    Mpms11_3_3,
    Mpms11_3_4,
    Mpms11_4_1,
    Mpms11_5,
    Mpms4_9_4,
    Mpms12_1_1,
    Mpms12_2,
    Mpms12_2_4,
    Mpms12_2_5,
    Mpms13_2,
    Mpms13_3,
    Mpms14_3,
    Mpms14_5,
    Mpms16_2,
    Mpms17_9,
    Mpms17_4,
    Mpms18_2,
    Mpms19_1,
    Mpms23_1,
}

/// Cómo se redondea una mitad exacta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    /// Al par (MPMS 11.1-2004 §11.1.5.4).
    HalfEven,
    /// Hacia arriba en valor absoluto («5 o más sube»).
    HalfUp,
}

impl Rounding {
    /// Redondea `x` al múltiplo de `inc` (potencia de 10) con esta regla.
    pub fn round(self, x: f64, inc: f64) -> f64 {
        match self {
            Rounding::HalfEven => mpms11_1::round_increment(x, inc),
            Rounding::HalfUp => mpms11_5::round_half_up(x, inc),
        }
    }
}

impl Norm {
    pub const ALL: [Norm; 23] = [
        Norm::Mpms2_2A,
        Norm::D1298,
        Norm::D4052,
        Norm::Mpms11_1,
        Norm::Mpms11_3_3,
        Norm::Mpms11_3_4,
        Norm::Mpms11_4_1,
        Norm::Mpms11_5,
        Norm::Mpms4_9_4,
        Norm::Mpms12_1_1,
        Norm::Mpms12_2,
        Norm::Mpms12_2_4,
        Norm::Mpms12_2_5,
        Norm::Mpms13_2,
        Norm::Mpms13_3,
        Norm::Mpms14_3,
        Norm::Mpms14_5,
        Norm::Mpms16_2,
        Norm::Mpms17_9,
        Norm::Mpms17_4,
        Norm::Mpms18_2,
        Norm::Mpms19_1,
        Norm::Mpms23_1,
    ];

    /// Nombre con la edición, como se cita en la app.
    pub fn name(self) -> &'static str {
        match self {
            Norm::Mpms2_2A => "API MPMS 2.2A (2019)",
            Norm::D1298 => "ASTM D1298-24",
            Norm::D4052 => "ASTM D4052-18a",
            Norm::Mpms11_1 => "API MPMS 11.1-2004",
            Norm::Mpms11_3_3 => "API MPMS 11.3.3 (2019)",
            Norm::Mpms11_3_4 => "API MPMS 11.3.4 (2019)",
            Norm::Mpms11_4_1 => "API MPMS 11.4.1 (2018)",
            Norm::Mpms11_5 => "API MPMS 11.5 (2009)",
            Norm::Mpms4_9_4 => "API MPMS 4.9.4 (2010, R2021)",
            Norm::Mpms12_1_1 => "API MPMS 12.1.1 (2019)",
            Norm::Mpms12_2 => "API MPMS 12.2 (2021)",
            Norm::Mpms12_2_5 => "API MPMS 12.2.5 (2001, R2016)",
            Norm::Mpms17_4 => "API MPMS 17.4 (2016)",
            Norm::Mpms14_3 => "API MPMS 14.3.4 (2019)",
            Norm::Mpms14_5 => "API MPMS 14.5 (2009, R2020)",
            Norm::Mpms16_2 => "API MPMS 16.2 (1994, R2012)",
            Norm::Mpms17_9 => "API MPMS 17.9 (2019)",
            Norm::Mpms18_2 => "API MPMS 18.2 (2016)",
            Norm::Mpms19_1 => "API MPMS 19.1 (2017, R2022)",
            Norm::Mpms23_1 => "API MPMS 23.1 (2016)",
            Norm::Mpms13_3 => "API MPMS 13.3 (2017)",
            Norm::Mpms13_2 => "API MPMS 13.2 (2018)",
            Norm::Mpms12_2_4 => "API MPMS 12.2.4 (1997, R2022)",
        }
    }

    /// Nombre corto, sin la edición entre paréntesis: «MPMS 16.2», «MPMS 11.1-2004».
    pub fn short_name(self) -> &'static str {
        let s = self.name();
        let s = s.strip_prefix("API ").unwrap_or(s);
        s.split_once(" (").map_or(s, |(a, _)| a)
    }

    /// Regla de redondeo de la norma (ver el encabezado del módulo).
    pub fn rounding(self) -> Rounding {
        match self {
            Norm::Mpms2_2A
            | Norm::D4052
            | Norm::Mpms11_3_3
            | Norm::Mpms11_4_1
            | Norm::Mpms11_5
            | Norm::Mpms4_9_4
            | Norm::Mpms12_1_1
            | Norm::Mpms12_2
            | Norm::Mpms12_2_4
            | Norm::Mpms12_2_5
            | Norm::Mpms13_2
            | Norm::Mpms13_3
            | Norm::Mpms14_3
            | Norm::Mpms14_5
            | Norm::Mpms16_2
            | Norm::Mpms17_9
            | Norm::Mpms17_4
            | Norm::Mpms18_2
            | Norm::Mpms19_1
            | Norm::Mpms23_1 => Rounding::HalfUp,
            Norm::D1298 | Norm::Mpms11_1 | Norm::Mpms11_3_4 => Rounding::HalfEven,
        }
    }

    /// Redondea `x` al múltiplo de `inc` con la regla de esta norma.
    pub fn round(self, x: f64, inc: f64) -> f64 {
        self.rounding().round(x, inc)
    }

    /// Cita de una sección de esta norma.
    pub const fn at(self, section: &'static str) -> Cite {
        Cite {
            norm: self,
            section,
        }
    }
}

/// Norma y sección de un resultado o de un error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cite {
    pub norm: Norm,
    /// Sección, ecuación o tabla, como la escribe la norma (p. ej. «§10.5» o «Ec. 13»).
    pub section: &'static str,
}

impl fmt::Display for Cite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.norm.name(), self.section)
    }
}

impl Cite {
    /// Un error con el límite o la cuenta de esta sección.
    pub const fn error(self, reason: Reason) -> NormError {
        NormError {
            reason,
            cite: Some(self),
        }
    }
}

/// Por qué una cuenta no da resultado.
#[derive(Debug, Clone, PartialEq)]
pub enum Reason {
    /// Falta un dato que esta cuenta necesita.
    Missing,
    /// Un dato que no puede ser: negativo, cero, no finito o fuera de lo que la cuenta admite.
    Invalid,
    /// No sirve la cantidad de datos: cuántos hay, el mínimo y, si lo hay, el máximo.
    Count {
        got: usize,
        min: usize,
        max: Option<usize>,
    },
    /// Fuera de rango de MPMS 11.1.
    Range(RangeError),
    /// La densidad del líquido no pasa de la del vapor o el aire (MPMS 16.2).
    LightLiquid,
    /// El líquido no cubre el sensor P2: la densidad ya no se puede medir (MPMS 16.2).
    P2Uncovered,
    /// El nivel queda por debajo del sensor P1 o por encima del P3 (MPMS 16.2).
    Level,
    /// Los volúmenes no caben uno en otro (MPMS 16.2).
    Volumes,
    /// El techo pesa más que el líquido (MPMS 16.2).
    Roof,
    /// El punto de sondeo queda fuera del tanque (MPMS 17.4).
    GaugePoint,
    /// No hay líquido contra el mamparo (MPMS 17.4).
    NoLiquid,
    /// Todos los viajes son de error grueso (MPMS 17.9).
    AllGross,
    /// No queda volumen entregado, o redondea a cero (MPMS 18.2).
    NoVolume,
    /// Medidas o niveles que no caben en el tanque (MPMS 19.1).
    Dimensions,
    /// Hace falta la presión de vapor a la máxima y a la mínima de la superficie (MPMS 19.1).
    NeedsExtremes,
    /// La presión de vapor llega a la atmosférica: el producto hierve (MPMS 19.1).
    Boiling,
}

impl Reason {
    /// Hay `got` datos y hacen falta `min` o más.
    pub const fn at_least(got: usize, min: usize) -> Reason {
        Reason::Count {
            got,
            min,
            max: None,
        }
    }

    /// Hay `got` datos y van de `min` a `max`.
    pub const fn between(got: usize, min: usize, max: usize) -> Reason {
        Reason::Count {
            got,
            min,
            max: Some(max),
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Reason::Missing => "falta un dato",
            Reason::Invalid => "hay un dato que no sirve para esta cuenta",
            Reason::Count { got, min, max } => {
                return match max {
                    Some(max) if max == min => write!(f, "hay {got} datos y hacen falta {min}"),
                    Some(max) => write!(f, "hay {got} datos y hacen falta de {min} a {max}"),
                    None => write!(f, "hay {got} datos y hacen falta {min} o más"),
                };
            }
            // Como `OutOfRange`: nombra la norma del rango.
            Reason::Range(e) => return write!(f, "Fuera de rango de MPMS 11.1-2004: {e}"),
            Reason::LightLiquid => "el líquido no es más denso que el vapor o el aire",
            Reason::P2Uncovered => "el líquido no cubre el sensor P2",
            Reason::Level => "el nivel no queda entre los sensores P1 y P3",
            Reason::Volumes => "los volúmenes no caben uno en otro",
            Reason::Roof => "el techo pesa más que el líquido",
            Reason::GaugePoint => "el punto de sondeo queda fuera del tanque",
            Reason::NoLiquid => "no hay líquido contra el mamparo",
            Reason::AllGross => "todos los viajes son de error grueso",
            Reason::NoVolume => "no queda volumen entregado",
            Reason::Dimensions => "las medidas o los niveles no caben en el tanque",
            Reason::NeedsExtremes => {
                "faltan las presiones de vapor a la máxima y a la mínima de la superficie"
            }
            Reason::Boiling => "la presión de vapor llega a la atmosférica: el producto hierve",
        })
    }
}

/// Error común del núcleo: el motivo, y la norma con la sección que pone el límite o define la
/// cuenta. `Display` lo da en español; la app arma su propio texto en los tres idiomas.
#[derive(Debug, Clone, PartialEq)]
pub struct NormError {
    pub reason: Reason,
    /// `None` si no es un límite de una norma (ver [`RangeError::cite`]).
    pub cite: Option<Cite>,
}

impl fmt::Display for NormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = self.reason.to_string();
        match self.cite {
            // Los rangos de 11.1 casi siempre traen su sección en el texto: no se repite.
            Some(c) if !reason.contains('§') => write!(f, "{reason} ({c})"),
            _ => f.write_str(&reason),
        }
    }
}

impl std::error::Error for NormError {}

impl From<RangeError> for NormError {
    fn from(e: RangeError) -> NormError {
        NormError {
            cite: e.cite(),
            reason: Reason::Range(e),
        }
    }
}

impl From<OutOfRange> for NormError {
    fn from(e: OutOfRange) -> NormError {
        e.0.into()
    }
}

/// Un resultado que sabe de qué norma y sección sale.
pub trait Cited {
    fn cite(&self) -> Cite;
}

impl RangeError {
    /// Sección de MPMS 11.1-2004 que pone el límite, si la hay. Un valor que falta o una
    /// lectura que no vale no son límites de la norma: `None`.
    pub fn cite(&self) -> Option<Cite> {
        let s = match self {
            RangeError::MissingValue | RangeError::InvalidReading | RangeError::Alpha60 => {
                return None;
            }
            RangeError::Temperature { .. } | RangeError::Pressure { .. } => "§11.1.6.1 paso 1",
            RangeError::Rho60Group { .. } => "§11.1.6.1 paso 3",
            RangeError::ObservedDensity { .. } => "§11.1.6.2 paso 1",
            RangeError::Rho60 { .. } => "§11.1.6.2",
            RangeError::Rho60Limit { .. } => "§11.1.6.2 pasos 6 y 7",
        };
        Some(Norm::Mpms11_1.at(s))
    }
}

impl OutOfRange {
    /// Norma y sección del límite que se pasó, si la hay.
    pub fn cite(&self) -> Option<Cite> {
        self.0.cite()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Group;

    #[test]
    fn rounding_by_norm() {
        // Mitad exacta: al par en 11.1, hacia arriba en 12.2.
        assert_eq!(Norm::Mpms11_1.round(25.05, 0.1), 25.0);
        assert_eq!(Norm::Mpms11_1.round(25.15, 0.1), 25.2);
        assert_eq!(Norm::Mpms12_2.round(25.05, 0.1), 25.1);
        assert_eq!(Norm::Mpms12_1_1.round(0.986595, 1e-5), 0.9866);
        assert_eq!(Norm::Mpms11_1.round(0.986585, 1e-5), 0.98658);
        // 11.3.3 §5.2: de cinco a nueve, sube.
        assert_eq!(Norm::Mpms11_3_3.round(0.986585, 1e-5), 0.98659);
        assert_eq!(Norm::Mpms11_3_4.round(0.986585, 1e-5), 0.98658);
        for n in Norm::ALL {
            assert!(!n.name().is_empty());
            assert_eq!(n.round(1.0, 0.01), 1.0);
        }
    }

    #[test]
    fn cites_read_like_the_app() {
        assert_eq!(
            Norm::Mpms12_2.at("Ec. 13").to_string(),
            "API MPMS 12.2 (2021) Ec. 13"
        );
        let e = RangeError::Temperature { t_f: 400.0 };
        assert_eq!(
            e.cite().unwrap().to_string(),
            "API MPMS 11.1-2004 §11.1.6.1 paso 1"
        );
        let g = RangeError::Rho60Group {
            rho60: 400.0,
            group: Group::Crude,
        };
        assert_eq!(g.cite().unwrap().section, "§11.1.6.1 paso 3");
        assert_eq!(RangeError::MissingValue.cite(), None);
    }

    #[test]
    fn short_names() {
        assert_eq!(Norm::Mpms16_2.short_name(), "MPMS 16.2");
        assert_eq!(Norm::Mpms2_2A.short_name(), "MPMS 2.2A");
        assert_eq!(Norm::Mpms11_1.short_name(), "MPMS 11.1-2004");
        assert_eq!(Norm::D1298.short_name(), "ASTM D1298-24");
    }

    #[test]
    fn errors_read_with_their_cite() {
        let e = Norm::Mpms16_2
            .at("§5.3 y §6.1.1")
            .error(Reason::P2Uncovered);
        assert_eq!(
            e.to_string(),
            "el líquido no cubre el sensor P2 (API MPMS 16.2 (1994, R2012) §5.3 y §6.1.1)"
        );
        let n = |r: Reason| Norm::Mpms17_9.at("§5.1").error(r).to_string();
        assert_eq!(
            n(Reason::between(21, 1, 20)),
            "hay 21 datos y hacen falta de 1 a 20 (API MPMS 17.9 (2019) §5.1)"
        );
        assert!(n(Reason::at_least(1, 2)).starts_with("hay 1 datos y hacen falta 2 o más ("));
        assert!(n(Reason::between(3, 5, 5)).starts_with("hay 3 datos y hacen falta 5 ("));
        // Se puede usar como cualquier error de Rust.
        let _: &dyn std::error::Error = &e;
    }

    /// Los errores de 11.1 conservan su cita, y el texto no repite la sección.
    #[test]
    fn range_errors_keep_their_cite() {
        let t = OutOfRange(RangeError::Temperature { t_f: 400.0 });
        let e = NormError::from(t.clone());
        assert_eq!(e.cite, t.cite());
        assert_eq!(e.reason, Reason::Range(t.0.clone()));
        assert_eq!(e.to_string(), t.to_string());
        let g = RangeError::Rho60Group {
            rho60: 400.0,
            group: Group::Crude,
        };
        let e = NormError::from(g);
        assert_eq!(e.cite, Some(Norm::Mpms11_1.at("§11.1.6.1 paso 3")));
        assert!(
            e.to_string()
                .ends_with("(API MPMS 11.1-2004 §11.1.6.1 paso 3)"),
            "{e}"
        );
        assert_eq!(NormError::from(RangeError::MissingValue).cite, None);
    }
}
