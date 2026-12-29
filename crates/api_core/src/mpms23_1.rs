//! API MPMS 23.1 (2016): conciliación de cantidades en oleoductos.
//!
//! - Pérdida o ganancia de un periodo (§4.2) y en % de los recibos o de las entregas.
//! - Los dos porcentajes acumulados: suma acumulada y suma móvil (§4.10).
//! - Límites de control con la desviación estándar de los datos (§4.4.5, A.1.1) y con los rangos
//!   entre factores de medidor contiguos (§4.6.4, A.1.2.1), y las señales de pérdida de control
//!   (§4.5.7 y §4.5.13).
//! - Recta de mínimos cuadrados (A.2) y coeficiente de correlación (A.1.2.2).
//!
//! La norma no dice cómo redondear una mitad: sube (supuesto).

use crate::norm::{Cite, Cited, Norm, NormError, Reason};

const N: Norm = Norm::Mpms23_1;

/// Datos mínimos para fijar límites de control: 24 en la práctica (§4.5.2; 30 en rigor).
pub const PRACTICAL_POINTS: usize = 24;
/// Puntos seguidos que ya son señal (§4.5.7).
pub const RUN: usize = 5;
/// d2 para rangos de dos en dos (A.1.2.1).
pub const D2: f64 = 1.128;

fn finite(v: &[f64]) -> bool {
    v.iter().all(|x| x.is_finite())
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// Cantidades de un periodo, todas en la misma unidad y a las mismas condiciones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    /// Inventario inicial, BI.
    pub opening: f64,
    /// Recibos, R.
    pub receipts: f64,
    /// Inventario final, CI.
    pub closing: f64,
    /// Entregas, D.
    pub deliveries: f64,
}

/// Contra qué se saca el porcentaje (§4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Receipts,
    Deliveries,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LossGain {
    /// Lo que entró al balance: BI + R.
    pub available: f64,
    /// Lo que salió o quedó: CI + D.
    pub accounted: f64,
    /// Pérdida o ganancia con la pérdida negativa (Ec. 1).
    pub quantity: f64,
    /// En % de los recibos o de las entregas, con el mismo signo.
    pub percent: f64,
}

impl Cited for LossGain {
    fn cite(&self) -> Cite {
        N.at("§4.2, Ec. 1")
    }
}

/// Pérdida o ganancia de un periodo. Error si un dato es negativo o si no hubo recibos (o
/// entregas) contra qué sacar el porcentaje.
pub fn loss_gain(p: Period, basis: Basis) -> Result<LossGain, NormError> {
    let v = [p.opening, p.receipts, p.closing, p.deliveries];
    let base = match basis {
        Basis::Receipts => p.receipts,
        Basis::Deliveries => p.deliveries,
    };
    if !finite(&v) || v.iter().any(|x| *x < 0.0) || base <= 0.0 {
        return Err(N.at("§4.2").error(Reason::Invalid));
    }
    let (available, accounted) = (p.opening + p.receipts, p.closing + p.deliveries);
    let quantity = accounted - available;
    Ok(LossGain {
        available,
        accounted,
        quantity,
        percent: quantity / base * 100.0,
    })
}

/// Un periodo dentro de los porcentajes acumulados.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cumulative {
    /// L/G del periodo, %.
    pub percent: f64,
    /// Suma acumulada de los porcentajes (§4.10.2, Tabla 1).
    pub sum: f64,
    /// L/G acumulado entre cantidad acumulada (§4.10.3, Tabla 2).
    pub moving: f64,
    /// Cantidad acumulada.
    pub throughput: f64,
    /// L/G acumulado.
    pub loss_gain: f64,
}

/// Porcentajes acumulados. Cada par es la cantidad del periodo (recibos o entregas) y su L/G, en
/// la misma unidad.
pub fn cumulative(periods: &[(f64, f64)]) -> Result<Vec<Cumulative>, NormError> {
    let cite = N.at("§4.10");
    if periods.is_empty() {
        return Err(cite.error(Reason::at_least(0, 1)));
    }
    if periods
        .iter()
        .any(|(t, l)| !t.is_finite() || !l.is_finite() || *t <= 0.0)
    {
        return Err(cite.error(Reason::Invalid));
    }
    let (mut sum, mut throughput, mut loss_gain) = (0.0, 0.0, 0.0);
    Ok(periods
        .iter()
        .map(|&(t, l)| {
            let percent = l / t * 100.0;
            sum += percent;
            throughput += t;
            loss_gain += l;
            Cumulative {
                percent,
                sum,
                moving: loss_gain / throughput * 100.0,
                throughput,
                loss_gain,
            }
        })
        .collect())
}

/// Una señal de que el sistema no está en control. Los puntos se cuentan desde cero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Un punto fuera de los límites (§4.5.13).
    Outside(usize),
    /// Cinco o más seguidos del mismo lado de la media: del primero al último (§4.5.7).
    SameSide { from: usize, to: usize, above: bool },
    /// Cinco o más seguidos subiendo o bajando: del primero al último (§4.5.7).
    Trend { from: usize, to: usize, up: bool },
}

/// Media, desviación y límites de control.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub mean: f64,
    /// Desviación estándar (σ de A.2) o la estimada con los rangos (s de A.4).
    pub sigma: f64,
    /// Promedio de los rangos contiguos, solo con ese método.
    pub range: Option<f64>,
    pub upper: f64,
    pub lower: f64,
}

impl Cited for Limits {
    fn cite(&self) -> Cite {
        N.at(if self.range.is_some() {
            "Anexo A, Ec. A.3 y A.4"
        } else {
            "§4.4.5 y Anexo A, Ec. A.1 y A.2"
        })
    }
}

impl Limits {
    /// Compara una serie, en orden, con la media y los límites.
    ///
    /// «Cinco puntos en una dirección» se cuenta como cinco puntos, es decir cuatro subidas o
    /// bajadas seguidas (lectura de §4.5.7). Un punto igual a la media o al anterior corta la
    /// racha.
    pub fn signals(&self, series: &[f64]) -> Vec<Signal> {
        // Holgura para que el error de representación no invente puntos fuera o rachas.
        let eps = 1e-12 * (1.0 + self.mean.abs());
        let sign = |d: f64| {
            if d > eps {
                1
            } else if d < -eps {
                -1
            } else {
                0
            }
        };
        let mut out: Vec<Signal> = series
            .iter()
            .enumerate()
            .filter(|(_, y)| **y > self.upper + eps || **y < self.lower - eps)
            .map(|(i, _)| Signal::Outside(i))
            .collect();
        let sides: Vec<i32> = series.iter().map(|y| sign(y - self.mean)).collect();
        for (from, to, s) in runs(&sides) {
            if to - from + 1 >= RUN {
                out.push(Signal::SameSide {
                    from,
                    to,
                    above: s > 0,
                });
            }
        }
        let moves: Vec<i32> = series.windows(2).map(|w| sign(w[1] - w[0])).collect();
        for (from, to, s) in runs(&moves) {
            // El movimiento `i` va del punto `i` al `i + 1`.
            if to - from + 2 >= RUN {
                out.push(Signal::Trend {
                    from,
                    to: to + 1,
                    up: s > 0,
                });
            }
        }
        out
    }
}

/// Rachas del mismo signo (sin contar los ceros): primero, último y signo.
fn runs(s: &[i32]) -> Vec<(usize, usize, i32)> {
    let mut out: Vec<(usize, usize, i32)> = Vec::new();
    for (i, x) in s.iter().enumerate().filter(|(_, x)| **x != 0) {
        match out.last_mut() {
            Some(l) if l.2 == *x && l.1 + 1 == i => l.1 = i,
            _ => out.push((i, i, *x)),
        }
    }
    out
}

/// Dos datos o más, todos finitos.
fn check_series(y: &[f64], section: &'static str) -> Result<(), NormError> {
    if y.len() < 2 {
        return Err(N.at(section).error(Reason::at_least(y.len(), 2)));
    }
    if !finite(y) {
        return Err(N.at(section).error(Reason::Invalid));
    }
    Ok(())
}

/// Límites con la desviación estándar de los datos, con n en el denominador (A.1 y A.2), a tres
/// desviaciones de la media (§4.4.5). Pide al menos dos datos.
pub fn control_limits(y: &[f64]) -> Result<Limits, NormError> {
    check_series(y, "§4.4.5")?;
    let m = mean(y);
    let sigma = (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
    Ok(Limits {
        mean: m,
        sigma,
        range: None,
        upper: m + 3.0 * sigma,
        lower: m - 3.0 * sigma,
    })
}

/// Promedio de los rangos entre factores contiguos, sin redondear (Ra de A.1.2.1).
fn mean_range(mf: &[f64]) -> f64 {
    let ranges: Vec<f64> = mf.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    mean(&ranges)
}

/// Media, rango promedio y desviación estimada sin redondear, para mostrarlos junto a los de
/// [`moving_range_limits`]. Error en los mismos casos.
pub fn moving_range_unrounded(mf: &[f64]) -> Result<(f64, f64, f64), NormError> {
    moving_range_limits(mf)?;
    let range = mean_range(mf);
    Ok((mean(mf), range, range / D2))
}

/// Límites de factores de medidor: con los rangos entre contiguos si hay menos de 24, y con la
/// desviación estándar de los datos si hay 24 o más (A.1.2.1 y §4.6.3).
pub fn meter_factor_limits(mf: &[f64]) -> Result<Limits, NormError> {
    if mf.len() < PRACTICAL_POINTS {
        moving_range_limits(mf)
    } else if mf.iter().any(|x| *x <= 0.0) {
        Err(N.at("§4.6.3").error(Reason::Invalid))
    } else {
        control_limits(mf)
    }
}

/// Límites para menos de 24 factores de medidor, con los rangos entre contiguos (A.3 y A.4).
/// Como en la Tabla A.2, la media, el rango promedio y la desviación se redondean a 0,00001
/// antes de seguir. Si ese redondeo deja en cero un rango que no lo es, los límites quedarían
/// pegados a la media y darían una falsa alarma: ahí la cadena sigue sin redondear (criterio
/// nuestro). Pide al menos dos factores.
pub fn moving_range_limits(mf: &[f64]) -> Result<Limits, NormError> {
    check_series(mf, "§4.6.4")?;
    if mf.iter().any(|x| *x <= 0.0) {
        return Err(N.at("§4.6.4").error(Reason::Invalid));
    }
    let (raw_mean, raw_range) = (mean(mf), mean_range(mf));
    let tiny = raw_range > 1e-12 && N.round(raw_range, 1e-5) == 0.0;
    let r5 = |x: f64| if tiny { x } else { N.round(x, 1e-5) };
    let m = r5(raw_mean);
    let range = r5(raw_range);
    let sigma = r5(range / D2);
    Ok(Limits {
        mean: m,
        sigma,
        range: Some(range),
        upper: m + 3.0 * sigma,
        lower: m - 3.0 * sigma,
    })
}

/// Recta Y = a + b·X por mínimos cuadrados (A.2) y correlación (A.1.2.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub mean_x: f64,
    pub mean_y: f64,
    /// Pendiente, b.
    pub slope: f64,
    /// Corte con el eje Y, a.
    pub intercept: f64,
    /// Coeficiente de correlación. `None` si todas las Y son iguales.
    pub correlation: Option<f64>,
}

impl Cited for Line {
    fn cite(&self) -> Cite {
        N.at("Anexo A, A.2")
    }
}

impl Line {
    /// Y de la recta en `x`.
    pub fn at(&self, x: f64) -> f64 {
        self.intercept + self.slope * x
    }
}

/// Recta de mínimos cuadrados. Error con menos de dos puntos o si todas las X son iguales.
pub fn least_squares(points: &[(f64, f64)]) -> Result<Line, NormError> {
    let (x, y): (Vec<f64>, Vec<f64>) = points.iter().copied().unzip();
    check_series(&x, "§A.2")?;
    check_series(&y, "§A.2")?;
    let (mean_x, mean_y) = (mean(&x), mean(&y));
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for (a, b) in points {
        let (dx, dy) = (a - mean_x, b - mean_y);
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    let same = |v: &[f64]| v.iter().all(|a| *a == v[0]);
    if same(&x) || sxx <= 0.0 {
        return Err(N.at("§A.2").error(Reason::Invalid));
    }
    let flat = same(&y) || syy <= 0.0;
    let slope = if flat { 0.0 } else { sxy / sxx };
    let intercept = mean_y - slope * mean_x;
    // Un corte que es solo el error de representación de la resta es cero.
    let noise = 1e-12 * (mean_y.abs() + (slope * mean_x).abs());
    Ok(Line {
        mean_x,
        mean_y,
        slope,
        intercept: if intercept.abs() <= noise {
            0.0
        } else {
            intercept
        },
        correlation: (!flat).then(|| (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)),
    })
}
