//! Comandos `convertir` (unidades de MPMS 11.1 §11.1.5.1 e IPTS-68, §11.1.5.3) y `masa`
//! (MPMS 11.5: densidad, masa y volumen). Los mismos cálculos e incrementos que la pantalla
//! Conversiones de la app; aquí no hay factores ni constantes.

use crate::args::{Args, CliError};
use crate::commands::{GROUPS, PRESSURE_UNITS, TEMP_UNITS, group, key_of, note_group, table};
use crate::link;
use crate::output::Output;
use api_core::calculator::TempUnit;
use api_core::conversions as cv;
use api_core::d1298::ReadingUnit;
use api_core::mpms11_1::{PressureUnit, round_increment};
use api_core::mpms11_5::{self as q, DensityBasis, QtyUnit, round_half_up, significant};

const DENSITY_UNITS: [(&str, ReadingUnit); 3] = [
    ("api", ReadingUnit::Api),
    ("dr", ReadingUnit::RelativeDensity),
    ("kgm3", ReadingUnit::KgM3),
];

/// Un valor en una unidad: clave, etiqueta, valor, incremento de §11.1.5.4, decimales y unidad.
type Line = (&'static str, &'static str, f64, f64, usize, &'static str);

/// Pone los valores redondeados y sin redondear, y el supuesto del redondeo del principal.
fn rows(o: &mut Output, lines: &[Line]) {
    for &(key, label, x, inc, dec, unit) in lines {
        o.rounded(key, label, round_increment(x, inc), dec, unit);
        if key == o.main {
            let unit = if unit.is_empty() {
                String::new()
            } else {
                format!(" {unit}")
            };
            o.assumptions.push(format!(
                "redondeado a {inc}{unit} (§11.1.5.4); sin redondear, {x:.6}{unit}"
            ));
        }
    }
    for &(key, label, x, _, _, unit) in lines {
        o.raw(raw_key(key), label, x, unit);
    }
}

fn raw_key(key: &'static str) -> &'static str {
    match key {
        "t_c" => "t_c_sin_redondear",
        "t_f" => "t_f_sin_redondear",
        "p_psig" => "p_psig_sin_redondear",
        "p_kpa" => "p_kpa_sin_redondear",
        "p_bar" => "p_bar_sin_redondear",
        "api60" => "api60_sin_redondear",
        "dr60" => "dr60_sin_redondear",
        "d60_kgm3" => "d60_kgm3_sin_redondear",
        "alfa60_f" => "alfa60_f_sin_redondear",
        _ => "alfa60_c_sin_redondear",
    }
}

fn limits(o: &mut Output, ok: bool, what: &str) {
    if !ok {
        o.warnings.push(format!(
            "Fuera de los límites de MPMS 11.1 §11.1.2.3 ({what})"
        ));
    }
}

pub fn units(a: &Args) -> Result<Output, CliError> {
    let mut o = Output::default();
    let (t, p, d, al) = (
        a.number("t")?,
        a.number("p")?,
        a.number("d")?,
        a.number("a")?,
    );
    let mut params = vec![("pantalla", "conversiones".to_string())];
    match (t, p, d, al) {
        (Some(x), None, None, None) => {
            let u = a.required_choice("ut", &TEMP_UNITS)?;
            a.finish()?;
            let r = cv::temperature(x, u)?;
            let from = if u == TempUnit::C { "°C" } else { "°F" };
            o.input("Temperatura (ITS-90)", format!("{x} {from}"));
            o.main = if u == TempUnit::C { "t_f" } else { "t_c" };
            rows(
                &mut o,
                &[
                    ("t_f", "Temperatura", r.f, 0.1, 1, "°F"),
                    ("t_c", "Temperatura", r.c, 0.05, 2, "°C"),
                ],
            );
            // 4 decimales, como la tabla de §11.1.5.2.
            o.rounded(
                "ipts68_f",
                "En IPTS-68",
                round_increment(r.ipts68_f, 1e-4),
                4,
                "°F",
            );
            o.rounded(
                "ipts68_c",
                "En IPTS-68",
                round_increment(r.ipts68_c, 1e-4),
                4,
                "°C",
            );
            o.raw("ipts68_f_sin_redondear", "En IPTS-68", r.ipts68_f, "°F");
            o.raw("ipts68_c_sin_redondear", "En IPTS-68", r.ipts68_c, "°C");
            limits(&mut o, r.in_limits, "−58 a 302 °F, −50 a 150 °C");
            params.extend([("t", x.to_string()), ("ut", key_of(&TEMP_UNITS, &u))]);
            o.standard = "API MPMS 11.1-2004 §11.1.5.1; IPTS-68, §11.1.5.3".into();
        }
        (None, Some(x), None, None) => {
            let u = a.required_choice("up", &PRESSURE_UNITS)?;
            a.finish()?;
            let r = cv::pressure(x, u)?;
            let (from, main) = match u {
                PressureUnit::Psig => ("psig", "p_kpa"),
                PressureUnit::Kpa => ("kPa", "p_psig"),
                PressureUnit::Bar => ("bar", "p_psig"),
            };
            o.input("Presión manométrica", format!("{x} {from}"));
            o.assumptions.push(crate::commands::GAUGE.into());
            o.main = main;
            rows(
                &mut o,
                &[
                    ("p_psig", "Presión manométrica", r.psig, 1.0, 0, "psig"),
                    ("p_kpa", "Presión manométrica", r.kpa, 5.0, 0, "kPa"),
                    ("p_bar", "Presión manométrica", r.bar, 0.05, 2, "bar"),
                ],
            );
            limits(&mut o, r.in_limits, "0 a 1500 psig");
            params.extend([("p", x.to_string()), ("up", key_of(&PRESSURE_UNITS, &u))]);
            o.standard = "API MPMS 11.1-2004 §11.1.5.1".into();
        }
        (None, None, Some(x), None) => {
            let u = a.required_choice("ud", &DENSITY_UNITS)?;
            a.finish()?;
            let r = cv::density60(x, u)?;
            let (label, from, main) = match u {
                ReadingUnit::Api => ("Gravedad API a 60 °F", " °API", "d60_kgm3"),
                ReadingUnit::RelativeDensity => ("Densidad relativa 60/60 °F", "", "api60"),
                ReadingUnit::KgM3 => ("Densidad a 60 °F", " kg/m³", "api60"),
            };
            o.input(label, format!("{x}{from}"));
            o.main = main;
            o.assumptions
                .push("densidad en vacío, a 60 °F antes y después".into());
            rows(
                &mut o,
                &[
                    ("api60", "Gravedad API a 60 °F", r.api, 0.1, 1, "°API"),
                    ("dr60", "Densidad relativa 60/60 °F", r.dr, 0.0001, 4, ""),
                    ("d60_kgm3", "Densidad a 60 °F", r.kgm3, 0.1, 1, "kg/m³"),
                ],
            );
            limits(&mut o, r.in_limits, "610.6 a 1163.5 kg/m³ a 60 °F");
            params.extend([("d", x.to_string()), ("ud", key_of(&DENSITY_UNITS, &u))]);
            o.standard = "API MPMS 11.1-2004 §11.1.5.1".into();
        }
        (None, None, None, Some(x)) => {
            let per_c = a.required_choice("ua", &[("F", false), ("C", true)])?;
            a.finish()?;
            if x.abs() < 1.0 {
                return Err(CliError::Usage("--a va en 10⁻⁶ (471 y no 0.000471)".into()));
            }
            let r = cv::alpha60(x * 1e-6, per_c)?;
            let from = if per_c {
                "×10⁻⁶ 1/°C"
            } else {
                "×10⁻⁶ 1/°F"
            };
            o.input("α60", format!("{x} {from}"));
            o.main = if per_c { "alfa60_f" } else { "alfa60_c" };
            rows(
                &mut o,
                &[
                    ("alfa60_f", "α60", r.per_f * 1e6, 0.1, 1, "×10⁻⁶ 1/°F"),
                    ("alfa60_c", "α60", r.per_c * 1e6, 0.2, 1, "×10⁻⁶ 1/°C"),
                ],
            );
            limits(&mut o, r.in_limits, "230 a 930 ×10⁻⁶ 1/°F");
            params.extend([
                ("a", x.to_string()),
                ("ua", if per_c { "C" } else { "F" }.into()),
            ]);
            o.standard = "API MPMS 11.1-2004 §11.1.5.1".into();
        }
        _ => {
            return Err(CliError::Usage(
                "da un solo valor: --t, --p, --d o --a, con su unidad".into(),
            ));
        }
    }
    o.link = link::build(&params);
    Ok(o)
}

/// Clave, unidad, clave de fila sin redondear y texto. Volúmenes en inglés a 60 °F y métricos
/// a 15 °C, como en 11.5.
const QTY: [(&str, QtyUnit, &str, &str); 9] = [
    ("bbl", QtyUnit::Bbl60, "bbl_60f", "bbl a 60 °F"),
    ("gal", QtyUnit::Gal60, "gal_60f", "gal a 60 °F"),
    ("m3", QtyUnit::M3At15, "m3_15c", "m³ a 15 °C"),
    ("l", QtyUnit::LAt15, "l_15c", "L a 15 °C"),
    ("mt", QtyUnit::Mt, "mt", "MT"),
    ("lt", QtyUnit::Lt, "lt", "LT"),
    ("st", QtyUnit::St, "st", "ST"),
    ("kg", QtyUnit::Kg, "kg", "kg"),
    ("lb", QtyUnit::Lb, "lb", "lb"),
];

fn qty(a: &Args, name: &str) -> Result<Option<usize>, CliError> {
    let all: Vec<(&str, usize)> = QTY.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
    a.choice(name, &all)
}

pub fn mass(a: &Args) -> Result<Output, CliError> {
    let mut o = Output {
        norms: ("API MPMS 11.5", " · API MPMS 11.1"),
        ..Output::default()
    };
    let g = group(a)?;
    let given: Vec<(&str, f64)> = ["api", "dr", "d15"]
        .into_iter()
        .filter_map(|k| a.number(k).transpose().map(|v| v.map(|x| (k, x))))
        .collect::<Result<_, _>>()?;
    let [(key, x)] = given[..] else {
        return Err(CliError::Usage(
            "da una sola densidad: --api, --dr o --d15".into(),
        ));
    };
    let (basis, label, unit) = match key {
        "api" => (DensityBasis::Api60, "Gravedad API a 60 °F", " °API"),
        "dr" => (DensityBasis::Rd60, "Densidad relativa 60/60 °F", ""),
        _ => (DensityBasis::Kgm3At15, "Densidad a 15 °C", " kg/m³"),
    };
    let amount = a.number("q")?;
    let (from, to) = (qty(a, "uq")?, qty(a, "a")?);
    let air = a.choice("masa", &[("vacio", false), ("aire", true)])?;
    a.finish()?;
    let amount = match (amount, from) {
        (Some(v), Some(u)) => Some((v, u)),
        (Some(_), None) => return Err(CliError::Usage("falta --uq (unidad de --q)".into())),
        (None, Some(_)) => return Err(CliError::Usage("falta --q (cantidad)".into())),
        (None, None) if to.is_some() => {
            return Err(CliError::Usage("--a va con --q y --uq".into()));
        }
        (None, None) => None,
    };
    let in_air = air.unwrap_or(false);
    let place = if in_air { "en aire" } else { "en vacío" };

    let d = q::densities(x, basis, g)?;
    let f = q::factors(&d, in_air);
    o.input(label, format!("{x}{unit}"));
    note_group(a, g, &mut o);
    let mut params = vec![
        ("pantalla", "conversiones".to_string()),
        ("md", x.to_string()),
        ("umd", key.to_string()),
        ("grupo", key_of(&GROUPS, &g)),
        ("masa", if in_air { "aire" } else { "vacio" }.into()),
    ];
    if air.is_some() {
        o.input("Masa", place.into());
    } else {
        o.assumptions.push(
            "masa en vacío, la que recomienda la norma (el peso de báscula es en aire)".into(),
        );
    }
    if let Some((v, i)) = amount {
        let (k, u, _, name) = QTY[i];
        o.input("Cantidad", format!("{v} {name}"));
        // Sin destino: toneladas métricas para un volumen y barriles para una masa.
        let to = to.unwrap_or(if u.is_mass() { 0 } else { 4 });
        o.main = QTY[to].2;
        let all = q::convert(&d, v, u, in_air)?;
        for ((_, u, key, name), x) in QTY.iter().zip(&all) {
            let inc = u.increment();
            let dec = (-inc.log10()).round().max(0.0) as usize;
            let label = if u.is_mass() {
                format!("Masa {place}")
            } else {
                "Volumen".to_string()
            };
            o.rounded(key, &label, round_half_up(*x, inc), dec, name);
        }
        for ((_, u, key, name), x) in QTY.iter().zip(&all) {
            let what = if u.is_mass() { "Masa" } else { "Volumen" };
            o.raw(raw_qty_key(key), what, *x, name);
        }
        if QTY[to].1 == QtyUnit::Kg {
            o.assumptions.push(
                "kg reportado a 0.1 kg, como la libra: no está en la tabla 1 de 11.5.1".into(),
            );
        }
        params.extend([("q", v.to_string()), ("uq", k.to_string())]);
    } else {
        o.main = if d.vcf_from_15 {
            "mt_por_m3"
        } else {
            "mt_por_bbl"
        };
    }
    for (key, label, x) in [
        ("mt_por_bbl", "MT por bbl a 60 °F", f.mt_per_bbl),
        ("bbl_por_mt", "bbl a 60 °F por MT", f.bbl_per_mt),
        ("lt_por_bbl", "LT por bbl a 60 °F", f.lt_per_bbl),
        ("st_por_bbl", "ST por bbl a 60 °F", f.st_per_bbl),
        ("lb_por_gal", "lb por gal a 60 °F", f.lb_per_gal),
        ("mt_por_m3", "MT por m³ a 15 °C", f.mt_per_m3),
        ("m3_por_mt", "m³ a 15 °C por MT", f.m3_per_mt),
        (
            "l15_por_bbl60",
            "L a 15 °C por bbl a 60 °F",
            f.l15_per_bbl60,
        ),
    ] {
        // Con cantidad, los factores van con lo que no se reporta; sin ella, son la respuesta.
        if amount.is_some() {
            o.raw(key, label, x, "");
        } else {
            o.text(key, label, &significant(x, 10));
        }
    }
    let r2 = |x: f64| round_half_up(x, 0.01);
    o.rounded("api60", "Gravedad API a 60 °F", r2(d.api60), 2, "°API");
    o.rounded(
        "dr60",
        "Densidad relativa 60/60 °F",
        round_half_up(d.rd60, 1e-5),
        5,
        "",
    );
    o.rounded("d60_kgm3", "Densidad a 60 °F", r2(d.kgm3_60), 2, "kg/m³");
    o.rounded("d15_kgm3", "Densidad a 15 °C", r2(d.kgm3_15), 2, "kg/m³");
    let (vcf_label, tb, part) = if d.vcf_from_15 {
        ("VCF de 15 °C a 60 °F", 54, "11.5.3")
    } else {
        (
            "VCF de 60 °F a 15 °C",
            6,
            if key == "dr" { "11.5.2" } else { "11.5.1" },
        )
    };
    o.rounded("vcf", vcf_label, d.vcf, 5, "");
    o.standard = format!(
        "API MPMS {part} (2009); VCF de MPMS 11.1-2004, {}; redondeo, tabla 1 de 11.5.1, mitad hacia arriba (§5.2)",
        table(tb, g)
    );
    o.link = link::build(&params);
    Ok(o)
}

fn raw_qty_key(key: &str) -> &'static str {
    match key {
        "bbl_60f" => "bbl_60f_sin_redondear",
        "gal_60f" => "gal_60f_sin_redondear",
        "m3_15c" => "m3_15c_sin_redondear",
        "l_15c" => "l_15c_sin_redondear",
        "mt" => "mt_sin_redondear",
        "lt" => "lt_sin_redondear",
        "st" => "st_sin_redondear",
        "kg" => "kg_sin_redondear",
        _ => "lb_sin_redondear",
    }
}
