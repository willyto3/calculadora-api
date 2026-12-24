//! API MPMS 17.9 (2019): factor de experiencia del buque (VEF).
//!
//! Método primario (§6 y Anexo A): relación buque / tierra de cada viaje a 5 decimales, media
//! de las cantidades no rechazadas a 5 decimales, banda de ±0,30 % de la media con sus límites a
//! 5 decimales y VEF = Σ buque / Σ tierra de los viajes que califican, a 4 decimales. Hacen
//! falta al menos 5 viajes que califiquen (§6.5) y se usan como máximo 20 (§5.1).
//!
//! Método alterno (Anexo F, normativo): prueba de Dixon al 90 % sobre las relaciones, repetida
//! hasta que no salga ninguna; VEF = promedio de las que quedan, a 5 y luego a 4 decimales.
//! Redondeo de la mitad hacia arriba (§6.2, nota).

use crate::norm::{Cite, Cited, Norm};

const N: Norm = Norm::Mpms17_9;

fn r(x: f64, inc: f64) -> f64 {
    N.round(x, inc)
}

/// Un viaje: TCV del buque y de tierra, en las mismas unidades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voyage {
    pub vessel: f64,
    pub shore: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Primary {
    pub ratios: Vec<f64>,
    pub mean: f64,
    pub low: f64,
    pub high: f64,
    /// Cuáles califican, en el orden de los viajes.
    pub qualifies: Vec<bool>,
    /// `None` con menos de 5 viajes que califican.
    pub vef: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VefError {
    /// Sin viajes, o con más de 20.
    Count,
    /// Una cantidad no es positiva.
    Value,
}

/// Método primario con los viajes no rechazados (§5.2), sin el viaje actual.
pub fn primary(voyages: &[Voyage]) -> Result<Primary, VefError> {
    if voyages.is_empty() || voyages.len() > 20 {
        return Err(VefError::Count);
    }
    if voyages.iter().any(|v| !(v.vessel > 0.0 && v.shore > 0.0)) {
        return Err(VefError::Value);
    }
    let ratios: Vec<f64> = voyages
        .iter()
        .map(|v| r(v.vessel / v.shore, 1e-5))
        .collect();
    let sv: f64 = voyages.iter().map(|v| v.vessel).sum();
    let ss: f64 = voyages.iter().map(|v| v.shore).sum();
    let mean = r(sv / ss, 1e-5);
    let (low, high) = (r(mean * 0.997, 1e-5), r(mean * 1.003, 1e-5));
    let qualifies: Vec<bool> = ratios.iter().map(|x| (low..=high).contains(x)).collect();
    let (qv, qs) = voyages
        .iter()
        .zip(&qualifies)
        .filter(|(_, q)| **q)
        .fold((0.0, 0.0), |(a, b), (v, _)| (a + v.vessel, b + v.shore));
    let vef = (qualifies.iter().filter(|q| **q).count() >= 5).then(|| r(qv / qs, 1e-4));
    Ok(Primary {
        ratios,
        mean,
        low,
        high,
        qualifies,
        vef,
    })
}

/// Valor crítico de Dixon al 90 % para n relaciones (3 a 20), de la estadística de Dixon.
pub fn dixon_critical_90(n: usize) -> Option<f64> {
    const C: [f64; 18] = [
        0.941, 0.765, 0.642, 0.560, 0.507, 0.554, 0.512, 0.477, 0.576, 0.546, 0.521, 0.546, 0.525,
        0.507, 0.490, 0.475, 0.462, 0.450,
    ];
    (3..=20).contains(&n).then(|| C[n - 3])
}

/// Cocientes de Dixon (del extremo bajo y del alto) de una lista ordenada.
pub fn dixon_ratios(s: &[f64]) -> Option<(f64, f64)> {
    let n = s.len();
    let ((a0, a1), (b0, b1)) = match n {
        3..=7 => (
            (s[1] - s[0], s[n - 1] - s[0]),
            (s[n - 1] - s[n - 2], s[n - 1] - s[0]),
        ),
        8..=10 => (
            (s[1] - s[0], s[n - 2] - s[0]),
            (s[n - 1] - s[n - 2], s[n - 1] - s[1]),
        ),
        11..=13 => (
            (s[2] - s[0], s[n - 2] - s[0]),
            (s[n - 1] - s[n - 3], s[n - 1] - s[1]),
        ),
        14..=20 => (
            (s[2] - s[0], s[n - 3] - s[0]),
            (s[n - 1] - s[n - 3], s[n - 1] - s[2]),
        ),
        _ => return None,
    };
    let q = |a: f64, b: f64| if b != 0.0 { a / b } else { 0.0 };
    Some((q(a0, a1), q(b0, b1)))
}

/// Un paso de la prueba: n, cocientes bajo y alto y valor crítico.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DixonStep {
    pub n: usize,
    pub low: f64,
    pub high: f64,
    pub critical: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alternate {
    pub kept: Vec<f64>,
    pub deleted: Vec<f64>,
    pub steps: Vec<DixonStep>,
    pub vef: Option<f64>,
}

/// Método alterno (Anexo F) con las relaciones buque / tierra de los viajes admisibles.
pub fn alternate(ratios: &[f64]) -> Result<Alternate, VefError> {
    if ratios.is_empty() || ratios.len() > 20 {
        return Err(VefError::Count);
    }
    if ratios.iter().any(|x| !x.is_finite() || *x <= 0.0) {
        return Err(VefError::Value);
    }
    let mut s: Vec<f64> = ratios.iter().map(|x| r(*x, 1e-5)).collect();
    s.sort_by(f64::total_cmp);
    let (mut deleted, mut steps) = (Vec::new(), Vec::new());
    while s.len() >= 3 {
        let (low, high) = dixon_ratios(&s).unwrap_or((0.0, 0.0));
        let critical = dixon_critical_90(s.len()).unwrap_or(f64::INFINITY);
        steps.push(DixonStep {
            n: s.len(),
            low,
            high,
            critical,
        });
        let (drop_low, drop_high) = (low > critical, high > critical);
        if !(drop_low || drop_high) {
            break;
        }
        if drop_high {
            deleted.extend(s.pop());
        }
        if drop_low {
            deleted.push(s.remove(0));
        }
    }
    let vef = (s.len() >= 5).then(|| r(r(s.iter().sum::<f64>() / s.len() as f64, 1e-5), 1e-4));
    Ok(Alternate {
        kept: s,
        deleted,
        steps,
        vef,
    })
}

impl Cited for Primary {
    fn cite(&self) -> Cite {
        N.at("§6 y Anexo A")
    }
}

impl Cited for Alternate {
    fn cite(&self) -> Cite {
        N.at("Anexo F")
    }
}
