//! Zonas de datos de MPMS 11.1-2004 §11.1.2.3: dónde hay datos medidos detrás del cálculo y
//! dónde la norma solo extiende las ecuaciones (extensión de 1980 y de 2000). La norma pide usar
//! con precaución lo calculado en las zonas ampliadas, porque no hay datos para establecer su
//! incertidumbre. El cálculo no se bloquea: solo se avisa.
//!
//! Los límites del CTL salen de las figuras de §11.1.2.3, que están dibujadas sin cotas: son
//! aproximados y, donde un borde es dudoso, se toma el lado que muestra el aviso. Los del CPL
//! salen del texto del apéndice B.

use crate::Group;

/// Zona de datos del CTL, por grupo, °API a 60 °F y temperatura en °F.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtlZone {
    /// Dentro de los datos originales de 1980.
    Original,
    /// Extensión de 1980: ecuaciones aplicadas fuera de los datos.
    Extension1980,
    /// Extensión de 2000.
    Extension2000,
}

/// Zona de datos del CPL (solo cuenta con presión mayor que cero).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CplZone {
    /// Dentro de los datos: 20 a 76 °API, 32 a 302 °F y hasta 711 psig.
    Data,
    /// Fuera de los datos, dentro del rango de 1984: 0 a 90 °API, −20 a 200 °F, hasta 1500 psig.
    Range1984,
    /// Extensión de 2000.
    Extension2000,
    /// Lubricantes: no entraron en los datos de compresibilidad (apéndice B).
    NoLubeData,
}

/// Zona de datos del CTL (figuras de §11.1.2.3).
pub fn ctl_zone(group: Group, api60: f64, t_f: f64) -> CtlZone {
    use CtlZone::*;
    if t_f < 0.0 {
        return Extension2000;
    }
    match group {
        Group::Crude | Group::Product => {
            // En productos, desde 85 °API todo es extensión de 2000.
            let max = if group == Group::Crude { 100.0 } else { 85.0 };
            if api60 < 0.0 || api60 > max {
                return Extension2000;
            }
            // Datos originales: 0 a 40 °API hasta 250 °F, 40 a 50 hasta 200 °F y 50 a 55 hasta
            // 150 °F. Extensión de 1980: 0 a 40 sobre 250 °F, 40 a 50 de 200 a 250 °F y desde
            // 50 °API (55 hasta 150 °F) hasta 200 °F. El resto, extensión de 2000.
            if api60 < 40.0 {
                if t_f <= 250.0 {
                    Original
                } else {
                    Extension1980
                }
            } else if api60 < 50.0 {
                if t_f <= 200.0 {
                    Original
                } else if t_f <= 250.0 {
                    Extension1980
                } else {
                    Extension2000
                }
            } else if t_f > 200.0 {
                Extension2000
            } else if api60 < 55.0 && t_f <= 150.0 {
                Original
            } else {
                Extension1980
            }
        }
        Group::Lubricant => {
            // Datos originales: un cuadro de unos 13 a 29,5 °API y 51 a 132 °F.
            if (13.0..=29.5).contains(&api60) && (51.0..=132.0).contains(&t_f) {
                Original
            } else {
                Extension1980
            }
        }
    }
}

/// Zona de datos del CPL (apéndice B). `None` sin presión: no hay CPL que avisar.
pub fn cpl_zone(group: Group, api60: f64, t_f: f64, p_psig: f64) -> Option<CplZone> {
    if p_psig <= 0.0 {
        return None;
    }
    Some(if group == Group::Lubricant {
        CplZone::NoLubeData
    } else if (20.0..=76.0).contains(&api60) && (32.0..=302.0).contains(&t_f) && p_psig <= 711.0 {
        CplZone::Data
    } else if (0.0..=90.0).contains(&api60) && (-20.0..=200.0).contains(&t_f) && p_psig <= 1500.0 {
        CplZone::Range1984
    } else {
        CplZone::Extension2000
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use CtlZone::*;

    #[test]
    fn crude_and_product_zones() {
        for g in [Group::Crude, Group::Product] {
            assert_eq!(ctl_zone(g, 30.0, 60.0), Original);
            assert_eq!(ctl_zone(g, 30.0, 250.0), Original);
            assert_eq!(ctl_zone(g, 30.0, 260.0), Extension1980);
            assert_eq!(ctl_zone(g, 45.0, 200.0), Original);
            assert_eq!(ctl_zone(g, 45.0, 220.0), Extension1980);
            assert_eq!(ctl_zone(g, 45.0, 260.0), Extension2000);
            assert_eq!(ctl_zone(g, 52.0, 140.0), Original);
            assert_eq!(ctl_zone(g, 60.0, 100.0), Extension1980);
            // Franja de 150 a 200 °F sobre 50 °API: extensión de 1980, no datos originales.
            assert_eq!(ctl_zone(g, 70.0, 175.0), Extension1980);
            assert_eq!(ctl_zone(g, 52.0, 175.0), Extension1980);
            assert_eq!(ctl_zone(g, 60.0, 210.0), Extension2000);
            assert_eq!(ctl_zone(g, -5.0, 60.0), Extension2000);
            assert_eq!(ctl_zone(g, 30.0, -10.0), Extension2000);
        }
        assert_eq!(ctl_zone(Group::Crude, 90.0, 100.0), Extension1980);
        assert_eq!(ctl_zone(Group::Product, 90.0, 100.0), Extension2000);
    }

    #[test]
    fn lube_zones() {
        assert_eq!(ctl_zone(Group::Lubricant, 20.0, 100.0), Original);
        assert_eq!(ctl_zone(Group::Lubricant, 20.0, 140.0), Extension1980);
        assert_eq!(ctl_zone(Group::Lubricant, 35.0, 100.0), Extension1980);
        assert_eq!(ctl_zone(Group::Lubricant, 20.0, -1.0), Extension2000);
    }

    #[test]
    fn cpl_zones() {
        assert_eq!(cpl_zone(Group::Crude, 30.0, 100.0, 0.0), None);
        assert_eq!(
            cpl_zone(Group::Crude, 30.0, 100.0, 500.0),
            Some(CplZone::Data)
        );
        assert_eq!(
            cpl_zone(Group::Crude, 30.0, 100.0, 800.0),
            Some(CplZone::Range1984)
        );
        assert_eq!(
            cpl_zone(Group::Crude, 10.0, 100.0, 100.0),
            Some(CplZone::Range1984)
        );
        assert_eq!(
            cpl_zone(Group::Crude, 30.0, 250.0, 800.0),
            Some(CplZone::Extension2000)
        );
        assert_eq!(
            cpl_zone(Group::Product, 95.0, 60.0, 100.0),
            Some(CplZone::Extension2000)
        );
        assert_eq!(
            cpl_zone(Group::Lubricant, 20.0, 100.0, 50.0),
            Some(CplZone::NoLubeData)
        );
    }
}
