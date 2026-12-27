//! `nucleo`: las funciones de MPMS 11.1 tal cual, en JSON, para que otros scripts (tanque,
//! medidor, conversiones, etanol) usen este núcleo sin repetir ninguna fórmula. Los nombres
//! de función y de campo son los de `vcf_11_1.py`, a quien reemplaza el puente de la skill.
//!
//!   nucleo tipo1  <rho60 kg/m³> <t °F> <P psig> <grupo> [alfa60]
//!   nucleo tipo2  <rho observada> <t °F> <P psig> <grupo> [alfa60]
//!   nucleo tipo1m <rho base> <base °C> <t °C> <P> <psig|kpa|bar> <grupo> [alfa60]
//!   nucleo tipo2m <rho observada> <t °C> <base °C> <P> <psig|kpa|bar> <grupo> [alfa60]
//!   nucleo redondear <x> <incremento>

use crate::args::CliError;
use crate::commands::check_convergence;
use api_core::mpms11_1::{self as m, Group, PressureUnit, Subgroup};

fn subgroup_key(s: Subgroup) -> &'static str {
    match s {
        Subgroup::Crude => "crudo",
        Subgroup::Gasoline => "gasolina",
        Subgroup::Transition => "transicion",
        Subgroup::Jet => "jet",
        Subgroup::FuelOil => "fueloil",
        Subgroup::Lubricant => "lubricante",
        Subgroup::Special => "especial",
    }
}

fn object(sg: Subgroup, fields: &[(&str, f64)]) -> String {
    let mut s = format!("{{\"subgrupo\":\"{}\"", subgroup_key(sg));
    for (k, v) in fields {
        s.push_str(&format!(",\"{k}\":{v:?}"));
    }
    s + "}"
}

fn type1_fields(f: &m::Type1) -> Vec<(&'static str, f64)> {
    vec![
        ("t68", f.t68),
        ("rho60_68", f.rho60_68),
        ("alfa60", f.alpha60),
        ("ctl", f.ctl),
        ("fp_psi", f.fp_psi),
        ("cpl", f.cpl),
        ("ctpl", f.ctpl),
        ("ctpl_red", f.ctpl_rounded),
        ("rho_tp", f.rho_tp),
    ]
}

pub fn run(a: &[String]) -> Result<String, CliError> {
    let usage = |m: &str| CliError::Usage(format!("nucleo: {m}"));
    let name = a.first().map(String::as_str).unwrap_or_default();
    let n = |i: usize| {
        a.get(i)
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite())
            .ok_or_else(|| usage(&format!("falta un número en la posición {i}")))
    };
    // Argumentos sin el α60 opcional, contando el nombre de la función.
    let arity = match name {
        "redondear" => 3,
        "tipo1" | "tipo2" => 5,
        "tipo1m" | "tipo2m" => 7,
        _ => {
            return Err(usage(
                "la función debe ser tipo1, tipo2, tipo1m, tipo2m o redondear",
            ));
        }
    };
    if a.len() < arity || a.len() > arity + usize::from(name != "redondear") {
        return Err(usage("cantidad de argumentos"));
    }
    if name == "redondear" {
        let inc = n(2)?;
        if inc <= 0.0 {
            return Err(usage("el incremento debe ser positivo"));
        }
        return Ok(format!("{{\"x\":{:?}}}", m::round_increment(n(1)?, inc)));
    }
    let group = match a[arity - 1].as_str() {
        "crudo" => Group::Crude,
        "producto" => Group::Product,
        "lubricante" => Group::Lubricant,
        _ => return Err(usage("el grupo debe ser crudo, producto o lubricante")),
    };
    let alpha = if a.len() > arity {
        Some(n(arity)?)
    } else {
        None
    };
    let pressure_unit = || match a[5].as_str() {
        "psig" => Ok(PressureUnit::Psig),
        "kpa" => Ok(PressureUnit::Kpa),
        "bar" => Ok(PressureUnit::Bar),
        _ => Err(usage("la presión debe ir en psig, kpa o bar")),
    };
    let mut warnings = Vec::new();
    match name {
        "tipo1" => {
            let f = m::type1(n(1)?, n(2)?, n(3)?, group, alpha)?;
            Ok(object(f.subgroup, &type1_fields(&f)))
        }
        "tipo2" => {
            let rho = n(1)?;
            let r = m::type2(rho, n(2)?, n(3)?, group, alpha)?;
            let residual = (rho - r.rho60 * r.factors.ctpl).abs();
            check_convergence(r.converged, residual, group, &mut warnings)?;
            let mut f = type1_fields(&r.factors);
            f.push(("rho60", r.rho60));
            f.push(("iteraciones", f64::from(r.iterations)));
            Ok(object(r.factors.subgroup, &f))
        }
        "tipo1m" => {
            let (rho, base) = (n(1)?, n(2)?);
            // El paso a 60 °F puede no converger: se revisa como en el Tipo 2.
            let b = m::type2(rho, m::c_to_f(base), 0.0, group, alpha)?;
            let residual = (rho - b.rho60 * b.factors.ctpl).abs();
            check_convergence(b.converged, residual, group, &mut warnings)?;
            let r = m::type1m(rho, base, n(3)?, n(4)?, pressure_unit()?, group, alpha)?;
            Ok(object(
                r.subgroup,
                &[
                    ("rho60", r.rho60),
                    ("ctl", r.ctl),
                    ("cpl", r.cpl),
                    ("ctpl", r.ctpl),
                    ("ctpl_red", r.ctpl_rounded),
                    ("rho_tp", r.rho_tp),
                ],
            ))
        }
        _ => {
            let (rho, base) = (n(1)?, n(3)?);
            let r = m::type2m(rho, n(2)?, base, n(4)?, pressure_unit()?, group, alpha)?;
            let residual = (rho - r.rho_base * r.ctpl).abs();
            check_convergence(r.converged, residual, group, &mut warnings)?;
            Ok(object(
                r.subgroup,
                &[
                    ("rho60", r.rho60),
                    ("rho_base", r.rho_base),
                    ("ctl", r.ctl),
                    ("cpl", r.cpl),
                    ("fp", r.fp),
                    ("ctpl", r.ctpl),
                    ("ctpl_red", r.ctpl_rounded),
                ],
            ))
        }
    }
}
