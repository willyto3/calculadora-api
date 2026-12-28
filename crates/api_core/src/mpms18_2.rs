//! API MPMS 18.2 (2016): crudo entregado de un tanque de producción a un camión, con la
//! incertidumbre del volumen neto (§13.2 y Anexo B).
//!
//! El volumen sale de dos lecturas de nivel (estático) o de un medidor (dinámico), y se lleva a
//! 60 °F y 0 psig con CTL y CPL de MPMS 11.1 para crudo. El Anexo B desprecia el paso de ITS-90 a
//! IPTS-68; aquí el CTL y el CPL son los de MPMS 11.1 completos, que a cinco decimales dan lo
//! mismo en los dos ejemplos, y las incertidumbres siguen el Anexo B.
//!
//! El GSV se calcula con CTL y CPL sin redondear, como en las demás calculadoras; los ejemplos
//! escriben los factores a cinco decimales, que puede cambiar el último centésimo de barril.
//! En los ejemplos el volumen neto sale del GSV ya redondeado a 0,01 bbl, y aquí también.
//! La norma no dice cómo redondear una mitad: sube (supuesto).

use crate::mpms11_1::{self, Group, api_to_kgm3, check_t_p};
use crate::norm::{Cite, Cited, Norm, NormError, Reason};

const N: Norm = Norm::Mpms18_2;
/// Dónde están las ecuaciones del volumen y sus incertidumbres.
const EQUATIONS: Cite = N.at("§13.2 y Anexo B");

/// K0 del crudo como lo usa el Anexo B (MPMS 11.1 lleva más cifras).
const K0: f64 = 341.0;
/// Densidad del agua a 60 °F del Anexo B, kg/m³ (MPMS 11.1-2004 usa 999,016).
const WATER60: f64 = 999.012;
/// Incertidumbre relativa de la correlación de α60 (Anexo B).
const ALPHA_CORRELATION: f64 = 0.033;
/// Incertidumbre relativa de la correlación de Fp (Anexo B).
const FP_CORRELATION: f64 = 0.065;

/// Un valor con su incertidumbre, ±, en la misma unidad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain {
    pub value: f64,
    pub delta: f64,
}

impl Uncertain {
    pub const fn new(value: f64, delta: f64) -> Uncertain {
        Uncertain { value, delta }
    }

    fn relative(self) -> f64 {
        self.delta / self.value
    }

    fn valid(self) -> bool {
        self.value.is_finite() && self.delta.is_finite() && self.delta >= 0.0
    }
}

/// Raíz de la suma de los cuadrados.
fn rss(terms: &[f64]) -> f64 {
    terms.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// Cómo se midió el volumen cargado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Volume {
    /// Niveles antes y después, con la tabla de aforo por unidad de nivel en cada zona, y el agua
    /// libre del fondo.
    Static {
        opening: Uncertain,
        table_opening: Uncertain,
        closing: Uncertain,
        table_closing: Uncertain,
        /// Nivel del agua libre: 0 si no se halló, con la incertidumbre de esa lectura.
        water: Uncertain,
        table_water: Uncertain,
    },
    /// Lecturas del medidor antes y después, y su factor.
    Dynamic {
        opening: Uncertain,
        closing: Uncertain,
        meter_factor: Uncertain,
    },
}

/// Lo que se mide aparte del volumen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conditions {
    /// Gravedad API a 60 °F.
    pub api60: Uncertain,
    /// Temperatura promedio, °F.
    pub t_f: Uncertain,
    /// Presión promedio, psig.
    pub p_psig: Uncertain,
    /// Agua y sedimento, % en volumen.
    pub sw: Uncertain,
}

/// Cuánto pone cada factor en la varianza del volumen neto; suman 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shares {
    pub volume: f64,
    pub ctl: f64,
    pub cpl: f64,
    pub csw: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Delivery {
    /// GOV (estático) o GV (dinámico): volumen bruto a las condiciones de medida.
    pub gross: Uncertain,
    /// Densidad a 60 °F, kg/m³ (Anexo B).
    pub rho60: Uncertain,
    /// Coeficiente de dilatación a 60 °F, 1/°F (Anexo B).
    pub alpha60: Uncertain,
    /// Compresibilidad, 1/psi (Anexo B).
    pub fp: Uncertain,
    pub ctl: Uncertain,
    pub cpl: Uncertain,
    pub csw: Uncertain,
    pub gsv: Uncertain,
    pub nsv: Uncertain,
    pub shares: Shares,
}

impl Cited for Delivery {
    fn cite(&self) -> Cite {
        EQUATIONS
    }
}

/// Volumen bruto y su incertidumbre (Anexo B).
///
/// En el estático, la ecuación impresa para la incertidumbre omite la de la lectura del agua
/// libre, pero el ±0,42 bbl del ejemplo 1 solo sale con ella. Se incluye; con cero queda la
/// ecuación impresa.
pub fn gross_volume(v: &Volume) -> Result<Uncertain, NormError> {
    let out = match v {
        Volume::Static {
            opening: a,
            table_opening: ta,
            closing: b,
            table_closing: tb,
            water: w,
            table_water: tw,
        } => {
            let all = [a, ta, b, tb, w, tw];
            if !all.iter().all(|x| x.valid() && x.value >= 0.0) {
                return Err(EQUATIONS.error(Reason::Invalid));
            }
            Uncertain {
                value: (b.value * tb.value - a.value * ta.value).abs() - w.value * tw.value,
                delta: rss(&all
                    .chunks(2)
                    .flat_map(|p| [p[0].value * p[1].delta, p[0].delta * p[1].value])
                    .collect::<Vec<_>>()),
            }
        }
        Volume::Dynamic {
            opening: a,
            closing: b,
            meter_factor: m,
        } => {
            if ![a, b, m].iter().all(|x| x.valid() && x.value >= 0.0) {
                return Err(EQUATIONS.error(Reason::Invalid));
            }
            let indicated = b.value - a.value;
            Uncertain {
                value: indicated * m.value,
                delta: rss(&[m.value * b.delta, m.value * a.delta, indicated * m.delta]),
            }
        }
    };
    if out.value > 0.0 {
        Ok(out)
    } else {
        Err(EQUATIONS.error(Reason::NoVolume))
    }
}

/// Cantidades de la entrega con su incertidumbre.
pub fn delivery(v: &Volume, c: &Conditions) -> Result<Delivery, NormError> {
    let gross = gross_volume(v)?;
    let all = [c.api60, c.t_f, c.p_psig, c.sw];
    if !all.iter().all(|x| x.valid()) || c.p_psig.value < 0.0 || !(0.0..100.0).contains(&c.sw.value)
    {
        return Err(EQUATIONS.error(Reason::Invalid));
    }
    // Con esa gravedad API no hay densidad.
    if c.api60.value <= -131.5 {
        return Err(Norm::Mpms11_1.at("§11.1.5.1").error(Reason::Invalid));
    }
    let (t, dt, p) = (c.t_f.value, c.t_f.value - 60.0, c.p_psig.value);
    check_t_p(t, p)?;
    let f = mpms11_1::type1(api_to_kgm3(c.api60.value), t, p, Group::Crude, None)?;

    // Anexo B: con su densidad del agua y sin el paso a IPTS-68.
    let rho = 141.5 / (131.5 + c.api60.value) * WATER60;
    let rel = c.api60.delta / (131.5 + c.api60.value);
    let alpha = K0 / (rho * rho);
    let d_alpha = rss(&[ALPHA_CORRELATION, 2.0 * rel]);
    let q = (793_920.0 + 2326.0 * t) / (rho * rho);
    let fp = (-1.9947 + 1.3427e-4 * t + q).exp() * 1e-5;
    let d_fp = rss(&[
        FP_CORRELATION,
        (1.3427e-4 + 2326.0 / (rho * rho)) * c.t_f.delta,
        2.0 * q * rel,
    ]);
    let r_ctl = (alpha * (1.0 + 1.6 * alpha * dt)).abs() * rss(&[dt * d_alpha, c.t_f.delta]);
    let r_cpl = f.cpl * fp * rss(&[p * d_fp, c.p_psig.delta]);

    let ctl = Uncertain::new(f.ctl, r_ctl * f.ctl);
    let cpl = Uncertain::new(f.cpl, r_cpl * f.cpl);
    let csw = Uncertain::new(1.0 - c.sw.value / 100.0, c.sw.delta / 100.0);
    let gsv = gross.value * f.ctpl;
    // Como en los dos ejemplos, el neto sale del GSV ya redondeado a 0,01 bbl. Si queda en cero no
    // hay entrega, ni ± relativo que dar.
    let reported = N.round(gsv, 0.01);
    if !(reported.is_finite() && reported > 0.0) {
        return Err(EQUATIONS.error(Reason::NoVolume));
    }
    let nsv = reported * csw.value;
    let terms = [gross.relative(), r_ctl, r_cpl, csw.relative()];
    let r_nsv = rss(&terms);
    let share = |x: f64| {
        if r_nsv > 0.0 {
            (x / r_nsv).powi(2)
        } else {
            0.0
        }
    };
    Ok(Delivery {
        gross,
        rho60: Uncertain::new(rho, rel * rho),
        alpha60: Uncertain::new(alpha, d_alpha * alpha),
        fp: Uncertain::new(fp, d_fp * fp),
        ctl,
        cpl,
        csw,
        gsv: Uncertain::new(gsv, rss(&terms[..3]) * gsv),
        nsv: Uncertain::new(nsv, r_nsv * nsv),
        shares: Shares {
            volume: share(terms[0]),
            ctl: share(terms[1]),
            cpl: share(terms[2]),
            csw: share(terms[3]),
        },
    })
}
