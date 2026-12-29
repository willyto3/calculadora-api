//! API MPMS 13.2 (2018): límites de control de los factores de medidor (§8.4 y Anexo C,
//! informativo). La norma no obliga ningún límite (§7, Tabla 1): son herramientas para que la
//! empresa fije sus criterios. Tres formas, con avg el promedio de los MF del periodo, N el
//! número de MF y n las corridas de cada uno:
//!
//! 1. Con la desviación estándar de los factores de prueba (C.1.1):
//!    avg ± t(0,997; N − 1) / √n · promedio(s).
//! 2. Con el rango de las corridas, s ≈ (r/r) % · MF / 100 / d2 (C.1.2), con el mismo factor.
//! 3. Gráfico XmR (C.1.3): avg ± 2,660 · promedio(mR), y 3,267 · promedio(mR) para el rango.
//!
//! t(0,997; ν) es el cuantil de Student a dos colas al 99,7 % (cerca de 3σ).

use crate::norm::{Cite, Cited, Norm, NormError, Reason};

const N: Norm = Norm::Mpms13_2;

/// d2 de los gráficos de control para n corridas (constantes estadísticas usuales).
pub fn d2(n: usize) -> Option<f64> {
    const D2: [f64; 9] = [
        1.128, 1.693, 2.059, 2.326, 2.534, 2.704, 2.847, 2.970, 3.078,
    ];
    (2..=10).contains(&n).then(|| D2[n - 2])
}

fn ln_gamma(x: f64) -> f64 {
    // Lanczos (g = 7, n = 9).
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        let pi = std::f64::consts::PI;
        return (pi / (pi * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = C[0];
    let t = x + 7.5;
    for (i, c) in C.iter().enumerate().skip(1) {
        a += c / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

fn beta_cf(a: f64, b: f64, x: f64) -> f64 {
    let tiny = 1e-300;
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    d = 1.0 / if d.abs() > tiny { d } else { tiny };
    let mut h = d;
    for m in 1..300 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        d = 1.0 / if d.abs() > tiny { d } else { tiny };
        c = 1.0 + aa / c;
        c = if c.abs() > tiny { c } else { tiny };
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        d = 1.0 / if d.abs() > tiny { d } else { tiny };
        c = 1.0 + aa / c;
        c = if c.abs() > tiny { c } else { tiny };
        let de = d * c;
        h *= de;
        if (de - 1.0).abs() < 1e-15 {
            break;
        }
    }
    h
}

fn inc_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let lbt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln();
    if x < (a + 1.0) / (a + b + 2.0) {
        lbt.exp() * beta_cf(a, b, x) / a
    } else {
        1.0 - lbt.exp() * beta_cf(b, a, 1.0 - x) / b
    }
}

fn t_cdf(t: f64, nu: f64) -> f64 {
    let p = 0.5 * inc_beta(nu / 2.0, 0.5, nu / (nu + t * t));
    if t > 0.0 { 1.0 - p } else { p }
}

/// t de Student a dos colas al 99,7 % con ν grados de libertad (la «t(0,997; N − 1)»).
pub fn t_3sigma(nu: usize) -> f64 {
    let p = 1.0 - 0.003 / 2.0;
    // Con ν = 1 (dos MF) la t es 212,2: el tope de la búsqueda tiene que pasar de ahí.
    let (mut lo, mut hi) = (0.0, 1000.0);
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if t_cdf(mid, nu as f64) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// Límites de control, sin redondear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub avg: f64,
    /// t / √n (métodos 1 y 2) o 2,660 (XmR).
    pub k: f64,
    pub upper: f64,
    pub lower: f64,
    /// XmR: promedio del rango móvil y su límite superior (3,267 · promedio).
    pub avg_mr: Option<f64>,
    pub upper_mr: Option<f64>,
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt()
}

/// Método 1 (C.1.1): factores de prueba de cada MF, todos con las mismas n corridas.
pub fn limits_from_trials(trials: &[Vec<f64>]) -> Result<Limits, NormError> {
    let bad = |reason| Err(N.at("§C.1.1").error(reason));
    let n = trials.first().map_or(0, Vec::len);
    if trials.len() < 2 {
        return bad(Reason::at_least(trials.len(), 2));
    }
    if n < 2 {
        return bad(Reason::at_least(n, 2));
    }
    if let Some(t) = trials.iter().find(|t| t.len() != n) {
        return bad(Reason::between(t.len(), n, n));
    }
    let mfs: Vec<f64> = trials.iter().map(|t| mean(t)).collect();
    let avg = mean(&mfs);
    let k = t_3sigma(mfs.len() - 1) / (n as f64).sqrt();
    let s = mean(&trials.iter().map(|t| sd(t)).collect::<Vec<_>>());
    Ok(Limits {
        avg,
        k,
        upper: avg + k * s,
        lower: avg - k * s,
        avg_mr: None,
        upper_mr: None,
    })
}

/// Método 2 (C.1.2): MF y rango de sus corridas en %, con n corridas por MF.
pub fn limits_from_range(
    mfs: &[f64],
    range_percent: &[f64],
    n: usize,
) -> Result<Limits, NormError> {
    let bad = |reason| N.at("§C.1.2").error(reason);
    let d = d2(n).ok_or_else(|| bad(Reason::between(n, 2, 10)))?;
    if mfs.len() < 2 {
        return Err(bad(Reason::at_least(mfs.len(), 2)));
    }
    if mfs.len() != range_percent.len() {
        let got = range_percent.len();
        return Err(bad(Reason::between(got, mfs.len(), mfs.len())));
    }
    let avg = mean(mfs);
    let k = t_3sigma(mfs.len() - 1) / (n as f64).sqrt();
    let s = mean(
        &mfs.iter()
            .zip(range_percent)
            .map(|(m, r)| r * m / 100.0 / d)
            .collect::<Vec<_>>(),
    );
    Ok(Limits {
        avg,
        k,
        upper: avg + k * s,
        lower: avg - k * s,
        avg_mr: None,
        upper_mr: None,
    })
}

/// Método 3 (C.1.3, gráfico XmR) con los MF en orden.
pub fn limits_xmr(mfs: &[f64]) -> Result<Limits, NormError> {
    if mfs.len() < 2 {
        return Err(N.at("§C.1.3").error(Reason::at_least(mfs.len(), 2)));
    }
    let avg = mean(mfs);
    let mr = mean(
        &mfs.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .collect::<Vec<_>>(),
    );
    Ok(Limits {
        avg,
        k: 2.660,
        upper: avg + 2.660 * mr,
        lower: avg - 2.660 * mr,
        avg_mr: Some(mr),
        upper_mr: Some(3.267 * mr),
    })
}

impl Cited for Limits {
    fn cite(&self) -> Cite {
        N.at("§8.4 y Anexo C")
    }
}
