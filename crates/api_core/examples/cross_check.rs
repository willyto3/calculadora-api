//! Lee casos por la entrada estándar (CSV) y escribe los resultados del núcleo en Rust.
//! Lo usa `tools/cross_check.py` para comparar contra las calculadoras de Python.
//!
//! Formato de entrada (una línea por caso):
//!   t1,<grupo>,<rho60>,<t_f>,<p_psig>
//!   t2,<grupo>,<rho_obs>,<t_f>,<p_psig>
//!   t2m,<grupo>,<rho_obs>,<t_c>,<base_c>,<p_kpa>
//!   t1m,<grupo>,<rho_base>,<base_c>,<t_c>,<p_kpa>
//!   d1298,<grupo>,<unidad api|dr|kgm3>,<lectura>,<t>,<base 60F|15C|20C>
//! Salida: la misma línea de entrada, `;` y los valores separados por comas, o `ERR`.

use api_core::d1298::{self, Base, ReadingUnit};
use api_core::mpms11_1::{self as m, Group, PressureUnit};
use std::io::{self, BufRead, Write};

fn group(s: &str) -> Group {
    match s {
        "crudo" => Group::Crude,
        "producto" => Group::Product,
        "lubricante" => Group::Lubricant,
        _ => panic!("grupo desconocido: {s}"),
    }
}

fn run(f: &[&str]) -> Result<Vec<f64>, String> {
    let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
    let e = |x: m::OutOfRange| x.to_string();
    Ok(match f[0] {
        "t1" => {
            let r = m::type1(n(2)?, n(3)?, n(4)?, group(f[1]), None).map_err(e)?;
            vec![r.ctl, r.fp_psi, r.cpl, r.ctpl, r.ctpl_rounded]
        }
        "t2" => {
            let r = m::type2(n(2)?, n(3)?, n(4)?, group(f[1]), None).map_err(e)?;
            vec![r.rho60, r.factors.ctpl_rounded]
        }
        "t2m" => {
            let r = m::type2m(
                n(2)?,
                n(3)?,
                n(4)?,
                n(5)?,
                PressureUnit::Kpa,
                group(f[1]),
                None,
            )
            .map_err(e)?;
            vec![r.rho_base, r.ctpl, r.ctpl_rounded]
        }
        "t1m" => {
            let r = m::type1m(
                n(2)?,
                n(3)?,
                n(4)?,
                n(5)?,
                PressureUnit::Kpa,
                group(f[1]),
                None,
            )
            .map_err(e)?;
            vec![r.ctpl, r.ctpl_rounded, r.rho60]
        }
        "d1298" => {
            let unit = match f[2] {
                "api" => ReadingUnit::Api,
                "dr" => ReadingUnit::RelativeDensity,
                _ => ReadingUnit::KgM3,
            };
            let base = match f[5] {
                "60F" => Base::F60,
                "15C" => Base::C15,
                _ => Base::C20,
            };
            let s = d1298::calculate(&d1298::Input {
                reading: n(3)?,
                unit,
                t: n(4)?,
                base,
                meniscus: 0.0,
                cert_correction: 0.0,
                group: group(f[1]),
                scale_ref: None,
            })
            .map_err(e)?;
            vec![
                s.step3_kgm3_hyc,
                s.step4b_dr60.or(s.step5_kgm3_base).unwrap_or(f64::NAN),
            ]
        }
        other => return Err(format!("operación desconocida: {other}")),
    })
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.expect("entrada");
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        match run(&f) {
            Ok(v) => {
                let vals: Vec<String> = v.iter().map(|x| format!("{x:.17e}")).collect();
                writeln!(out, "{line};{}", vals.join(",")).unwrap();
            }
            Err(_) => writeln!(out, "{line};ERR").unwrap(),
        }
    }
}
