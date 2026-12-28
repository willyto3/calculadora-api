//! API MPMS 17.4 (2016): fórmula de cuña para cantidades a bordo (OBQ) o remanentes (ROB),
//! Anexo C (normativo) y ejemplo A.3.
//!
//! Con F = asiento / LBP: sondeo ajustado en el mamparo de popa A = (U − D · F) · F + S (C.2.1);
//! largo de la cuña A / F, y si pasa del largo del tanque L no hay cuña y se usa la corrección
//! por asiento (C.2.2). Con la altura A / 2 se lee la tabla del tanque (buque a nivel) y la cuña
//! es V = Tv · A / (L · F). La fórmula simplificada (C.3, cascos muy curvos) es V = A² · W / (2F).
//! Con el buque apopado al revés (por la proa), U se cambia por L − U. Todas las longitudes en la
//! misma unidad; se calcula en cadena y solo se redondea el resultado (§7).

use crate::norm::{Cite, Cited, Norm};

const N: Norm = Norm::Mpms17_4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WedgeInput {
    /// U: distancia del mamparo de popa al punto de sondeo (C.2.1).
    pub u: f64,
    /// D: altura de referencia (C.2.1).
    pub d: f64,
    /// Asiento y eslora entre perpendiculares (LBP): F = asiento / LBP.
    pub trim: f64,
    pub lbp: f64,
    /// S: sondeo observado (C.2.1).
    pub s: f64,
    /// L: largo del tanque.
    pub l: f64,
    /// Volumen de la tabla del tanque a la altura A / 2, si ya se leyó.
    pub table_volume: Option<f64>,
    /// Buque apopado por la proa («reverse wedge»).
    pub by_head: bool,
}

/// Por qué no hay cuña que calcular.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WedgeError {
    /// El asiento, la eslora o el largo del tanque no son positivos.
    Data,
    /// El punto de sondeo queda fuera del tanque: U mayor que L, por la popa o por la proa.
    GaugePoint,
    /// El sondeo ajustado A no es positivo: no hay líquido contra el mamparo (C.1 a).
    NoLiquid,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wedge {
    pub f: f64,
    pub a: f64,
    pub length: f64,
    pub half_a: f64,
    /// `false`: el líquido llega más allá del tanque; no hay cuña.
    pub is_wedge: bool,
    /// Sondeo en cero: el punto está seco y no es parte de la superficie de la cuña, como pide
    /// C.1 c). Lo calculado es un tope.
    pub dry: bool,
    pub volume: Option<f64>,
}

/// Sondeo ajustado A = (U − D · F) · F + S (C.2.1).
pub fn adjusted_sounding(u: f64, d: f64, f: f64, s: f64) -> f64 {
    (u - d * f) * f + s
}

/// ¿Hay cuña? El largo A / F no puede pasar del largo del tanque (C.2.2).
pub fn is_wedge(a: f64, f: f64, l: f64) -> bool {
    a / f <= l
}

/// Pasos 1 a 4 del Anexo C.
pub fn wedge(i: &WedgeInput) -> Result<Wedge, WedgeError> {
    if !(i.trim > 0.0 && i.lbp > 0.0 && i.l > 0.0) {
        return Err(WedgeError::Data);
    }
    if !(0.0..=i.l).contains(&i.u) {
        return Err(WedgeError::GaugePoint);
    }
    let f = i.trim / i.lbp;
    let u = if i.by_head { i.l - i.u } else { i.u };
    let a = adjusted_sounding(u, i.d, f, i.s);
    if a.is_nan() || a <= 0.0 {
        return Err(WedgeError::NoLiquid);
    }
    let length = a / f;
    let is_wedge = is_wedge(a, f, i.l);
    Ok(Wedge {
        f,
        a,
        length,
        half_a: a / 2.0,
        is_wedge,
        dry: i.s <= 0.0,
        volume: i
            .table_volume
            .filter(|_| is_wedge)
            .map(|tv| tv * a / (i.l * f)),
    })
}

/// Fórmula simplificada V = A² · W / (2F) (C.3), en las unidades medidas.
pub fn wedge_simplified(a: f64, w: f64, f: f64) -> f64 {
    a * a * w / (2.0 * f)
}

/// Redondeo del resultado final.
pub fn round(x: f64, inc: f64) -> f64 {
    N.round(x, inc)
}

impl Cited for Wedge {
    fn cite(&self) -> Cite {
        N.at("Anexo C")
    }
}
