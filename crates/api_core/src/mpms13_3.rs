//! API MPMS 13.3 (2017): incertidumbre de medición.
//!
//! Incertidumbre estándar de una componente: normal, u = U / k (k = 1 si la fuente da una
//! desviación estándar); rectangular, u = a / √3 (§4.18.4); triangular, u = a / √6 (§4.18.3);
//! Tipo A de n corridas, u = s / √n (Ec. 4), o con el rango w, s ≈ w / D(n) (Anexo E). La
//! combinada es u² = Σ(c · u)² más los grupos de correlación ±1, cada uno como [Σ r · c · u]²
//! (Ec. 7, 7a y 7b). La expandida es U = k · u, con k = 2 (cerca del 95 %, §5.9). Todas las u
//! y c van relativas o todas absolutas (§4.17.1, nota 1).

use crate::norm::{Cite, Cited, Norm, NormError, Reason};

const N: Norm = Norm::Mpms13_3;

/// D(n) para pasar del rango a la desviación estándar (constantes estadísticas usuales, d2).
pub fn d_n(n: usize) -> Option<f64> {
    const D: [f64; 24] = [
        1.128, 1.693, 2.059, 2.326, 2.534, 2.704, 2.847, 2.970, 3.078, 3.173, 3.258, 3.336, 3.407,
        3.472, 3.532, 3.588, 3.640, 3.689, 3.735, 3.778, 3.819, 3.858, 3.895, 3.931,
    ];
    (2..=25).contains(&n).then(|| D[n - 2])
}

pub fn u_rectangular(a: f64) -> f64 {
    a / 3f64.sqrt()
}

pub fn u_triangular(a: f64) -> f64 {
    a / 6f64.sqrt()
}

pub fn u_normal(expanded: f64, k: f64) -> f64 {
    expanded / k
}

/// Tipo A de n valores (Ec. 4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeA {
    pub mean: f64,
    pub s: f64,
    pub u: f64,
    pub u_rel: f64,
}

impl Cited for TypeA {
    fn cite(&self) -> Cite {
        N.at("§5.5.5, Ec. 4")
    }
}

pub fn type_a(values: &[f64]) -> Result<TypeA, NormError> {
    let n = values.len();
    if n < 2 {
        return Err(N.at("§5.5.5, Ec. 4").error(Reason::at_least(n, 2)));
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    let s = (values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n as f64 - 1.0)).sqrt();
    let u = s / (n as f64).sqrt();
    Ok(TypeA {
        mean,
        s,
        u,
        u_rel: u / mean,
    })
}

/// Con el rango w de n valores (Anexo E): s = w / D(n) y u = s / √n.
pub fn from_range(w: f64, n: usize) -> Result<(f64, f64), NormError> {
    let cite = N.at("§5.5.5.2.2 y Anexo E");
    let d = d_n(n).ok_or_else(|| cite.error(Reason::between(n, 2, 25)))?;
    let s = w / d;
    Ok((s, s / (n as f64).sqrt()))
}

/// Una componente: coeficiente de sensibilidad c e incertidumbre estándar u.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Component {
    pub c: f64,
    pub u: f64,
}

/// Una componente de un grupo correlacionado, con r = ±1 respecto a la primera (Ec. 7b).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Correlated {
    pub r: f64,
    pub c: f64,
    pub u: f64,
}

/// Incertidumbre combinada (Ec. 7, 7a y 7b).
pub fn combine(uncorrelated: &[Component], groups: &[Vec<Correlated>]) -> f64 {
    let a: f64 = uncorrelated.iter().map(|x| (x.c * x.u).powi(2)).sum();
    let b: f64 = groups
        .iter()
        .map(|g| g.iter().map(|x| x.r * x.c * x.u).sum::<f64>().powi(2))
        .sum();
    (a + b).sqrt()
}

/// Incertidumbre expandida U = k · u (§5.9).
pub fn expanded(u: f64, k: f64) -> f64 {
    k * u
}

/// Redondeo de un resultado según la regla de la ficha de la norma.
pub fn round(x: f64, inc: f64) -> f64 {
    N.round(x, inc)
}
