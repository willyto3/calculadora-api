//! Capa de la app (`api_core::calculator`) sin el control de convergencia del programa, para
//! compararla contra las calculadoras de Python (`tools/compare_app_layer.py`).
//!
//! Entrada CSV:
//!   obs,<tipo>,<valor>,<t>,<t2 o vacío>,<F|C>,<grupo>,<menisco>,<cert>,<termómetro>,<vidrio 0|1>
//!   vcf,<rho60>,<grupo>,<t>,<F|C>,<p>,<psig|kpa|bar>,<60F|15C|20C>
//! Salida: valores separados por comas, o `ERR;<mensaje>`.

use api_core::calculator::*;
use api_core::d1298::Base;
use api_core::{Group, PressureUnit};
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("entrada");
        let f: Vec<&str> = line.split(',').collect();
        let n = |i: usize| f[i].parse::<f64>().expect("número");
        let group = |s: &str| match s {
            "crudo" => Group::Crude,
            "producto" => Group::Product,
            _ => Group::Lubricant,
        };
        let tu = |s: &str| if s == "C" { TempUnit::C } else { TempUnit::F };
        let res = if f[0] == "obs" {
            observed_to_base(&ObservedInput {
                kind: match f[1] {
                    "api" => ReadingKind::Api,
                    "dr" => ReadingKind::RelativeDensity,
                    "d15" => ReadingKind::Density15,
                    _ => ReadingKind::Density20,
                },
                value: n(2),
                t: n(3),
                t_final: (!f[4].is_empty()).then(|| n(4)),
                t_unit: tu(f[5]),
                group: group(f[6]),
                meniscus: n(7),
                cert_correction: n(8),
                thermometer_correction: n(9),
                glass_hydrometer: f[10] == "1",
                scale_ref: None,
            })
            .map(|r| {
                vec![
                    r.rho60,
                    r.dr60,
                    r.api60,
                    r.rho15,
                    r.rho20,
                    r.vcf_observed_rounded,
                    report::api(r.api60),
                    report::dr(r.dr60),
                    report::kgm3(r.rho15),
                    report::kgm3(r.rho20),
                    f64::from(u8::from(r.converged)),
                ]
            })
        } else {
            volume_correction(&VcfInput {
                rho60: n(1),
                group: group(f[2]),
                t: n(3),
                t_unit: tu(f[4]),
                p: n(5),
                p_unit: match f[6] {
                    "psig" => PressureUnit::Psig,
                    "kpa" => PressureUnit::Kpa,
                    _ => PressureUnit::Bar,
                },
                base: match f[7] {
                    "60F" => Base::F60,
                    "15C" => Base::C15,
                    _ => Base::C20,
                },
            })
            .map(|r| vec![r.ctl, r.cpl, r.ctpl, r.ctpl_rounded, r.fp_psi])
        };
        match res {
            Ok(v) => {
                let v: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
                println!("{}", v.join(","));
            }
            Err(e) => println!("ERR;{e}"),
        }
    }
}
