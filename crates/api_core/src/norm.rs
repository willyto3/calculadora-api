//! Las normas del núcleo en un solo lugar: su nombre con la edición, la regla de redondeo de
//! cada una y la cita (norma y sección) de cada resultado y de cada error de rango.
//!
//! Reglas de redondeo:
//! - API MPMS 11.1-2004 §11.1.5.4: la mitad exacta va al par (25,05 → 25,0).
//! - API MPMS 11.4.1 (Tabla 2), 11.5 (§4), 12.1.1 (§6.2) y 12.2 (§6.2.2): la mitad sube
//!   («5 o más sube»), en un solo paso.
//! - ASTM D1298-24 §11 y D4052 §14 reportan con MPMS 11.1, así que siguen su regla. D4052 cuenta
//!   cifras significativas; eso lo hace la interfaz.
//! - MPMS 11.3.3 y 11.3.4 dan los decimales del reporte (Tabla 1 de 11.3.3) sin decir cómo
//!   redondear una mitad: se toma la de 11.1, de la que son aplicaciones especiales (supuesto).
//! - MPMS 2.2A da los decimales en sus ejemplos (Anexos A y B) sin decir cómo redondear una
//!   mitad: sube (supuesto). MPMS 14.3, 14.5, 16.2, 18.2, 19.1 y 23.1
//!   tampoco lo dicen: sube (supuesto).
//!
//! Las funciones de redondeo de cada módulo siguen existiendo; [`Norm::round`] es la puerta
//! única que dice cuál aplica, y da exactamente los mismos números.

use crate::mpms11_1::{self, RangeError};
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

    /// Regla de redondeo de la norma (ver el encabezado del módulo).
    pub fn rounding(self) -> Rounding {
        match self {
            Norm::Mpms2_2A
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
            Norm::D1298 | Norm::D4052 | Norm::Mpms11_1 | Norm::Mpms11_3_3 | Norm::Mpms11_3_4 => {
                Rounding::HalfEven
            }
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

impl mpms11_1::OutOfRange {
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
}
