//! `--test`: casos publicados en las normas, corridos por los mismos comandos que usa la
//! conversación. Valores de §10.4 de ASTM D1298-24, de §11.1.5 a §11.1.7 de MPMS 11.1-2004 (los
//! volúmenes, de su Adenda 2) y de MPMS 11.5.1 y 11.5.3.

use crate::commands;
use crate::output::Value;
use std::process::ExitCode;

/// (argumentos, clave, valor de la norma, tolerancia relativa).
#[allow(clippy::excessive_precision)]
const CASES: [(&str, &str, f64, f64); 27] = [
    (
        "lectura --tipo api --valor 33.2 --t 77 --ut F",
        "dr60_sin_redondear",
        0.865678279,
        2e-9,
    ),
    (
        "lectura --tipo api --valor 33.2 --t 77 --ut F",
        "api60",
        32.0,
        0.0,
    ),
    (
        "lectura --tipo d15 --valor 858.29 --t 25 --ut C",
        "d15_kgm3_sin_redondear",
        865.207470082,
        5e-9,
    ),
    (
        "lectura --tipo dr --valor 0.859138 --t 77 --ut F",
        "dr60",
        0.8657,
        0.0,
    ),
    (
        "vcf --api 17.785 --t -27.7 --ut F",
        "ctpl_sin_redondear",
        1.033011591958,
        5e-9,
    ),
    (
        "vcf --api -10 --t 301.93 --ut F --p 1500 --up psig",
        "ctpl_sin_redondear",
        0.944111726603,
        5e-9,
    ),
    (
        "vcf --dr 0.7943 --t 85 --ut F --p 247.3 --up psig --grupo producto",
        "ctpl",
        0.98846,
        0.0,
    ),
    (
        "vcf --api 48.0015 --t 55.9 --ut F --p 350 --up psig --grupo producto",
        "ctpl_sin_redondear",
        1.004320311396,
        5e-9,
    ),
    (
        "vcf --api 42.9 --t 129.3 --ut F --p 138.8 --up psig --grupo lubricante",
        "ctpl_sin_redondear",
        0.970909629855,
        5e-9,
    ),
    (
        "linea --tipo kgm3 --valor 823.7 --t 80.3 --ut F --base 60F",
        "d60_kgm3_sin_redondear",
        832.048516184234,
        5e-9,
    ),
    (
        "linea --tipo api --valor 41.4 --t 72 --ut F --p 375 --up psig --base 60F --grupo producto",
        "d60_kgm3_sin_redondear",
        820.670624131605,
        5e-9,
    ),
    (
        "linea --tipo kgm3 --valor 853.7 --t 84.5 --ut F --p 573 --up psig --base 60F --alfa60 0.00057634",
        "d60_kgm3_sin_redondear",
        863.403098613648,
        5e-9,
    ),
    (
        "linea --tipo kgm3 --valor 721.1 --t 82.35 --ut C --p 10005 --up kpa --base 15C --grupo producto",
        "d15_kgm3_sin_redondear",
        770.842780077632,
        5e-9,
    ),
    (
        "linea --tipo kgm3 --valor 823.7 --t 26.8 --ut C --base 15C",
        "ctpl",
        0.98951,
        0.0,
    ),
    (
        "linea --tipo kgm3 --valor 865.6 --t 20 --ut C --p 11.25 --up bar --base 15C --grupo producto",
        "d15_kgm3_sin_redondear",
        868.425929024799,
        5e-9,
    ),
    (
        "linea --tipo kgm3 --valor 853.7 --t 29.18 --ut C --p 395 --up kpa --base 15C --alfa60 0.0005763",
        "ctpl",
        0.98553,
        0.0,
    ),
    (
        "linea --tipo kgm3 --valor 1204.6 --t -49.97 --ut C --p 31.1 --up bar --base 15C --grupo lubricante",
        "ctpl",
        1.03570,
        0.0,
    ),
    (
        "vcf --api 17.785 --t -27.7 --ut F --v 987.99",
        "v_base",
        1020.605122738520,
        1e-9,
    ),
    (
        "vcf --d15 772.3 --t -32.8 --ut C --p 24.6 --up bar --v 9885 --uv m3",
        "v_base",
        10380.7584211291,
        1e-9,
    ),
    (
        "linea --tipo dr --valor 0.7233 --t -57.95 --ut F --p 113.5 --up psig --base 60F --tm 301.95 --pm 1342 --v 9988.7 --ven densidad",
        "v_base",
        10879.5060165477,
        1e-9,
    ),
    (
        "linea --tipo dr --valor 0.7233 --t -57.95 --ut F --p 113.5 --up psig --base 60F --tm 301.95 --pm 1342 --v 9988.7 --ven densidad",
        "v_medidor",
        12729.4544055576,
        1e-9,
    ),
    (
        "linea --tipo kgm3 --valor 823.687 --t 26.82 --ut C --base 15C --tm 90 --v 1247.65 --ven densidad",
        "v_medidor",
        1324.08293887418,
        1e-9,
    ),
    ("convertir --t 14.9 --ut C", "ipts68_f", 58.8266, 0.0),
    (
        "masa --api 58.61 --grupo producto --q 361901 --uq bbl",
        "mt",
        42783.4818,
        0.0,
    ),
    (
        "masa --api 58.61 --grupo producto --q 24386 --uq gal --a lb",
        "lb",
        151325.4,
        0.0,
    ),
    (
        "masa --d15 743.57 --grupo producto --q 10 --uq l --a kg --masa aire",
        "kg_sin_redondear",
        7.4248,
        5e-6,
    ),
    ("masa --d15 743.57 --grupo producto", "vcf", 0.99932, 0.0),
];

/// Casos que la norma declara fuera de rango (§11.1.6.2 ej. 10 y 11).
const OUT_OF_RANGE: [&str; 2] = [
    "linea --tipo api --valor 169.16 --t -58.05 --ut F --base 60F",
    "linea --tipo api --valor -13.88 --t 302.08 --ut F --p 1500.12 --up psig --base 60F",
];

fn argv(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

#[cfg(test)]
pub fn commands_for_tests() -> impl Iterator<Item = &'static str> {
    CASES.iter().map(|c| c.0).chain([
        "vcf --api 60 --t 175 --ut F --p 900 --up psig --base 15C",
        "vcf --api -5 --t -30 --ut F --p 1400 --up psig",
        "linea --tipo kgm3 --valor 880 --t 150 --ut F --p 100 --up psig --base 60F --grupo lubricante --tm 200",
        "convertir --a 471 --ua F",
        "convertir --p 2000 --up psig",
        "convertir --d 0.85 --ud dr",
        "lectura --tipo api --valor 40 --t 100 --t2 100.35 --ut F --sin-vidrio",
        "calibracion --densidad 850 --t-cal 20 --ref 15",
    ])
}

/// Devuelve la lista de fallos.
pub fn failures() -> Vec<String> {
    let mut bad = Vec::new();
    for (line, key, want, rel) in CASES {
        let got = commands::run(&argv(line)).ok().and_then(|o| {
            o.rows
                .iter()
                .find(|r| r.key == key)
                .and_then(|r| match r.value {
                    Value::Rounded(x, _) | Value::Raw(x) => Some(x),
                    Value::Text(_) => None,
                })
        });
        let ok = got.is_some_and(|x| (x - want).abs() <= rel.max(1e-14) * want.abs());
        if !ok {
            bad.push(format!("{line} -> {key} = {got:?}, la norma da {want}"));
        }
    }
    for line in OUT_OF_RANGE {
        if !matches!(commands::run(&argv(line)), Err(e) if e.exit_code() == 2) {
            bad.push(format!("{line} debió dar fuera de rango"));
        }
    }
    bad
}

pub fn run() -> ExitCode {
    let bad = failures();
    if bad.is_empty() {
        println!(
            "OK: {} ejemplos de ASTM D1298-24, API MPMS 11.1-2004 y API MPMS 11.5 coinciden. {}",
            CASES.len() + OUT_OF_RANGE.len(),
            crate::version()
        );
        ExitCode::SUCCESS
    } else {
        println!("FALLAN:\n  {}", bad.join("\n  "));
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_examples_pass_through_the_cli() {
        assert_eq!(failures(), Vec::<String>::new());
    }

    #[test]
    fn unconverged_result_is_an_error() {
        // El núcleo devuelve ρ60 recortada al límite del grupo; aquí debe ser error.
        let e = commands::run(&argv(
            "linea --tipo kgm3 --valor 1195 --t 302 --ut F --base 60F",
        ));
        assert!(matches!(e, Err(e) if e.exit_code() == 2));
    }

    #[test]
    fn misspelled_option_and_missing_units_are_rejected() {
        for l in [
            "lectura --tipo api --valor 33.2 --t 77",
            "lectura --tipo api --valor 33.2 --t 77 --ut F --meniscus 0.1",
            "vcf --api 32 --d15 865 --t 30 --ut C",
            "vcf --api 32 --t 30 --ut C --p 100",
        ] {
            assert!(
                matches!(commands::run(&argv(l)), Err(e) if e.exit_code() == 64),
                "{l}"
            );
        }
    }

    #[test]
    fn meter_and_mass_options_that_do_not_fit_are_rejected() {
        for l in [
            "linea --tipo kgm3 --valor 850 --t 20 --ut C --base 15C --pm 100 --up kpa",
            "linea --tipo kgm3 --valor 850 --t 20 --ut C --base 15C --tm 30 --v 10",
            "linea --tipo kgm3 --valor 850 --t 20 --ut C --base 15C --v 10 --ven medidor",
            "vcf --api 32 --t 30 --ut C --v -1",
            "convertir --t 20 --ut C --p 3 --up bar",
            "convertir --a 0.000471 --ua F",
            "masa --api 32 --q 10",
            "masa --api 32 --d15 850 --q 10 --uq bbl",
        ] {
            assert!(
                matches!(commands::run(&argv(l)), Err(e) if e.exit_code() == 64),
                "{l}"
            );
        }
    }
}
