//! Comandos `lectura`, `vcf`, `linea` y `calibracion`. Todo el cálculo es de `api_core`.

use crate::args::{Args, CliError};
use crate::output::Output;
use crate::{card, convert, link};
use api_core::calculator::{
    self, BaseDensities, ObservedInput, ReadingKind, T_SPREAD_LIMIT_C, TempUnit, VcfInput, report,
};
use api_core::d1298::Base;
use api_core::mpms11_1::{self as m, Group, PressureUnit};
use api_core::zones::{self, CplZone, CtlZone};

/// Residuo |ρo − ρ60·CTPL| (kg/m³) hasta el que se acepta, con aviso, un producto refinado
/// que no convergió junto a la frontera de un subgrupo (§11.1.6.2 paso 6). La norma no fija
/// un número; en 180 000 casos junto a las fronteras el mayor residuo fue 0.00002 kg/m³.
const MAX_FLAGGED_RESIDUAL: f64 = 0.001;

pub const GROUPS: [(&str, Group); 3] = [
    ("crudo", Group::Crude),
    ("producto", Group::Product),
    ("lubricante", Group::Lubricant),
];
const KINDS: [(&str, ReadingKind); 4] = [
    ("api", ReadingKind::Api),
    ("dr", ReadingKind::RelativeDensity),
    ("d15", ReadingKind::Density15),
    ("d20", ReadingKind::Density20),
];
pub const TEMP_UNITS: [(&str, TempUnit); 2] = [("F", TempUnit::F), ("C", TempUnit::C)];
pub const PRESSURE_UNITS: [(&str, PressureUnit); 3] = [
    ("psig", PressureUnit::Psig),
    ("kpa", PressureUnit::Kpa),
    ("bar", PressureUnit::Bar),
];
const BASES: [(&str, Base); 3] = [("60F", Base::F60), ("15C", Base::C15), ("20C", Base::C20)];

#[derive(Clone, Copy, PartialEq)]
enum LineUnit {
    Api,
    Dr,
    Kgm3,
}

/// Unidad en que el usuario dio el volumen: solo se muestra, no cambia el cálculo.
const VOLUME_UNITS: [(&str, &str); 4] = [("bbl", "bbl"), ("gal", "gal"), ("m3", "m³"), ("l", "L")];
const LINE_UNITS: [(&str, LineUnit); 3] = [
    ("api", LineUnit::Api),
    ("dr", LineUnit::Dr),
    ("kgm3", LineUnit::Kgm3),
];

type Command = fn(&Args) -> Result<Output, CliError>;

pub fn run(argv: &[String]) -> Result<Output, CliError> {
    let (command, flags): (Command, &[&str]) = match argv[0].as_str() {
        "lectura" => (reading, &["json", "sin-vidrio"]),
        "vcf" => (vcf, &["json"]),
        "linea" => (line, &["json"]),
        "calibracion" => (calibration, &["json"]),
        "convertir" => (convert::units, &["json"]),
        "masa" => (convert::mass, &["json"]),
        other => return Err(CliError::Usage(format!("comando desconocido «{other}»"))),
    };
    let a = Args::parse(&argv[1..], flags)?;
    let image = a.text("imagen").map(String::from);
    if image
        .as_ref()
        .is_some_and(|p| !p.to_lowercase().ends_with(".png"))
    {
        return Err(CliError::Usage("--imagen debe terminar en .png".into()));
    }
    let mut o = command(&a)?;
    if let Some(path) = image {
        // Sin imagen la respuesta sigue completa en texto: se avisa y no se pierde el cálculo.
        match card::png(&o).and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string())) {
            Ok(()) => o.image = Some(path),
            Err(e) => o
                .warnings
                .push(format!("No se pudo guardar la imagen en {path}: {e}")),
        }
    }
    Ok(o)
}

pub fn temp_label(u: TempUnit) -> &'static str {
    match u {
        TempUnit::F => "°F",
        TempUnit::C => "°C",
    }
}

/// Clave de una opción a partir de su valor, para el enlace.
pub fn key_of<T: PartialEq>(all: &[(&'static str, T)], x: &T) -> String {
    all.iter()
        .find(|(_, v)| v == x)
        .map_or("", |(k, _)| *k)
        .into()
}

/// Letra de las tablas de MPMS 11.1 por grupo.
pub fn table(n: u8, g: Group) -> String {
    let letter = match g {
        Group::Crude => 'A',
        Group::Product => 'B',
        Group::Lubricant => 'D',
    };
    format!("Tabla {n}{letter}")
}

/// Anota el grupo entre los datos, o entre los supuestos si no se dio.
pub fn note_group(a: &Args, g: Group, o: &mut Output) {
    let name = match g {
        Group::Crude => "crudo",
        Group::Product => "productos refinados",
        Group::Lubricant => "aceites lubricantes",
    };
    o.input("Grupo de producto", name.into());
    if a.text("grupo").is_none() {
        o.assumptions.push(format!("grupo {name}"));
    }
}

fn pressure_label(unit: PressureUnit) -> &'static str {
    match unit {
        PressureUnit::Psig => "psig",
        PressureUnit::Kpa => "kPa",
        PressureUnit::Bar => "bar",
    }
}

/// Avisos de zona ampliada de §11.1.2.3 y de los datos de compresibilidad (apéndice B). Dicen
/// lo mismo que la app; las zonas las decide el núcleo.
fn zone_warnings(o: &mut Output, g: Group, rho60: f64, t_f: f64, p_psig: f64, place: &str) {
    let api = m::kgm3_to_api(rho60);
    let ctl = match zones::ctl_zone(g, api, t_f) {
        CtlZone::Original => None,
        CtlZone::Extension1980 => {
            Some("fuera de los datos de 1980, el CTL sale de la extensión de 1980")
        }
        CtlZone::Extension2000 => Some("en la extensión de 2000"),
    };
    if let Some(z) = ctl {
        o.warnings.push(format!(
            "{place}Densidad y temperatura {z}, sin datos medidos que lo respalden: hay que usarlo con precaución (MPMS 11.1 §11.1.2.3)"
        ));
    }
    let cpl = match zones::cpl_zone(g, api, t_f, p_psig) {
        None | Some(CplZone::Data) => return,
        Some(CplZone::Range1984) => {
            "CPL extrapolado, fuera de los datos de compresibilidad (20 a 76 °API, 32 a 302 °F, hasta 711 psig; MPMS 11.1, apéndice B)"
        }
        Some(CplZone::Extension2000) => {
            "CPL de la extensión de 2000, fuera del rango de 1984 (0 a 90 °API, −20 a 200 °F, hasta 1500 psig; MPMS 11.1 §11.1.2.3)"
        }
        Some(CplZone::NoLubeData) => {
            "CPL extrapolado: los lubricantes no entraron en los datos de compresibilidad (MPMS 11.1, apéndice B)"
        }
    };
    o.warnings.push(format!("{place}{cpl}"));
}

/// Volumen opcional: positivo o cero, en la unidad del usuario.
fn volume(a: &Args) -> Result<Option<(f64, &'static str)>, CliError> {
    let unit = a.choice("uv", &VOLUME_UNITS)?;
    match a.number("v")? {
        Some(v) if v < 0.0 => Err(CliError::Usage("--v no puede ser negativo".into())),
        None if unit.is_some() => Err(CliError::Usage("--uv va con --v".into())),
        v => Ok(v.map(|v| (v, unit.unwrap_or("")))),
    }
}

/// Volumen a la base, redondeado y sin redondear, en la unidad que dio el usuario.
fn volume_rows(o: &mut Output, base: Base, v: f64, unit: &'static str) {
    let given = if unit.is_empty() {
        ", en la unidad dada"
    } else {
        ""
    };
    let label = format!("Volumen a {}{given}", base.label());
    o.rounded("v_base", &label, v, 3, unit);
    o.raw("v_base_sin_redondear", &label, v, unit);
}

/// La norma trabaja con presión manométrica (MPMS 11.1 §11.1.6.1).
pub const GAUGE: &str = "presión dada tomada como manométrica";

/// Anota la presión entre los datos, o 0 psig entre los supuestos si no se dio.
fn note_pressure(a: &Args, p: f64, unit: PressureUnit, o: &mut Output) {
    let label = pressure_label(unit);
    if a.text("p").is_some() {
        o.input("Presión manométrica", format!("{p} {label}"));
        o.assumptions.push(GAUGE.into());
    } else {
        o.assumptions.push("presión manométrica de 0 psig".into());
    }
}

pub fn group(a: &Args) -> Result<Group, CliError> {
    Ok(a.choice("grupo", &GROUPS)?.unwrap_or(Group::Crude))
}

/// Presión manométrica: si se da, su unidad es obligatoria. Negativa cuenta como 0.
fn pressure(a: &Args, warnings: &mut Vec<String>) -> Result<(f64, PressureUnit), CliError> {
    let unit = a.choice("up", &PRESSURE_UNITS)?;
    match (a.number("p")?, unit) {
        (None, _) => Ok((0.0, unit.unwrap_or(PressureUnit::Psig))),
        (Some(p), Some(u)) => {
            if p < 0.0 {
                warnings.push("Presión negativa: se toma 0 psig (MPMS 11.1 §11.1.6.1)".into());
            }
            Ok((p, u))
        }
        (Some(_), None) => Err(CliError::Usage("falta --up (psig, kpa o bar)".into())),
    }
}

/// El núcleo marca la falta de convergencia pero igual devuelve un número. La norma pide
/// error, salvo en productos junto a una frontera de subgrupo, donde pide marcarlo
/// (§11.1.6.2 pasos 6 y 7).
pub fn check_convergence(
    converged: bool,
    residual: f64,
    group: Group,
    warnings: &mut Vec<String>,
) -> Result<(), CliError> {
    if converged {
        return Ok(());
    }
    if group == Group::Product && residual <= MAX_FLAGGED_RESIDUAL {
        warnings.push(format!(
            "La iteración no convergió (frontera de subgrupo); residuo {residual:.6} kg/m³ (MPMS 11.1 §11.1.6.2 paso 6)"
        ));
        return Ok(());
    }
    Err(CliError::Range(format!(
        "Fuera de rango de MPMS 11.1-2004: la iteración no converge, ρ60 queda fuera del rango del grupo {} (§11.1.6.2 pasos 6 y 7; residuo {residual:.3} kg/m³)",
        group.label()
    )))
}

fn base_rows(o: &mut Output, r: &BaseDensities) {
    o.rounded(
        "api60",
        "Gravedad API a 60 °F",
        report::api(r.api60),
        1,
        "°API",
    );
    o.rounded(
        "dr60",
        "Densidad relativa 60/60 °F",
        report::dr(r.dr60),
        4,
        "",
    );
    o.rounded(
        "d15_kgm3",
        "Densidad a 15 °C",
        report::kgm3(r.rho15),
        1,
        "kg/m³",
    );
    o.rounded(
        "d20_kgm3",
        "Densidad a 20 °C",
        report::kgm3(r.rho20),
        1,
        "kg/m³",
    );
    o.rounded(
        "d60_kgm3",
        "Densidad a 60 °F",
        report::kgm3(r.rho60),
        1,
        "kg/m³",
    );
}

fn reading(a: &Args) -> Result<Output, CliError> {
    let input = ObservedInput {
        kind: a.required_choice("tipo", &KINDS)?,
        value: a.required("valor")?,
        t: a.required("t")?,
        t_final: a.number("t2")?,
        t_unit: a.required_choice("ut", &TEMP_UNITS)?,
        group: group(a)?,
        meniscus: a.number("menisco")?.unwrap_or(0.0),
        cert_correction: a.number("cert-hidrometro")?.unwrap_or(0.0),
        thermometer_correction: a.number("cert-termometro")?.unwrap_or(0.0),
        glass_hydrometer: !a.flag("sin-vidrio"),
        // La escala del hidrómetro es la de la base; la Ec. 10 (§10.5) no tiene opción aquí.
        scale_ref: None,
    };
    a.finish()?;
    let r = calculator::observed_to_base(&input)?;
    let mut o = Output::default();

    let (t_f, t_unit) = match r.base {
        Base::F60 => (r.t_used, "°F"),
        Base::C15 | Base::C20 => (m::c_to_f(r.t_used), "°C"),
    };
    let rho_obs = match &r.d1298 {
        Some(s) => s.step3_kgm3_hyc,
        None => {
            let v = input.value + input.meniscus + input.cert_correction;
            match input.kind {
                ReadingKind::Api => m::api_to_kgm3(v),
                ReadingKind::RelativeDensity => m::dr_to_kgm3(v),
                ReadingKind::Density15 | ReadingKind::Density20 => v,
            }
        }
    };
    let ctpl60 = m::type1(r.rho60, t_f, 0.0, input.group, None)?.ctpl;
    let residual = (rho_obs - r.rho60 * ctpl60).abs();
    check_convergence(r.converged, residual, input.group, &mut o.warnings)?;

    let tu = temp_label(input.t_unit);
    let (reading_label, reading_unit) = match input.kind {
        ReadingKind::Api => ("Lectura", " °API"),
        ReadingKind::RelativeDensity => ("Lectura, DR 60/60 °F", ""),
        ReadingKind::Density15 => ("Lectura, referencia 15 °C", " kg/m³"),
        ReadingKind::Density20 => ("Lectura, referencia 20 °C", " kg/m³"),
    };
    o.main = match input.kind {
        ReadingKind::Api => "api60",
        ReadingKind::RelativeDensity => "dr60",
        ReadingKind::Density15 => "d15_kgm3",
        ReadingKind::Density20 => "d20_kgm3",
    };
    let mut link_params = vec![
        ("tipo", key_of(&KINDS, &input.kind)),
        ("valor", input.value.to_string()),
        ("t", input.t.to_string()),
    ];
    o.input(reading_label, format!("{}{reading_unit}", input.value));
    if let Some(t2) = input.t_final {
        o.input("Temperatura inicial", format!("{} {tu}", input.t));
        o.input("Temperatura final", format!("{t2} {tu}"));
        link_params.push(("t2", t2.to_string()));
    } else {
        o.input("Temperatura", format!("{} {tu}", input.t));
    }
    link_params.push(("ut", key_of(&TEMP_UNITS, &input.t_unit)));
    note_group(a, input.group, &mut o);
    link_params.push(("grupo", key_of(&GROUPS, &input.group)));
    if input.glass_hydrometer {
        o.input("Hidrómetro de vidrio", "sí".into());
        o.assumptions.push("hidrómetro de vidrio".into());
    } else {
        o.input("Hidrómetro de vidrio", "no".into());
    }
    match input.t_final {
        None => o.assumptions.push("una sola temperatura".into()),
        Some(t2) => {
            // El núcleo promedia y redondea a 0.1 en la unidad de la lectura; aquí solo se dice.
            let used = match (r.base, input.t_unit) {
                (Base::F60, TempUnit::C) => m::f_to_c(r.t_used),
                (Base::C15 | Base::C20, TempUnit::F) => m::c_to_f(r.t_used),
                _ => r.t_used,
            };
            o.input("Temperatura usada", format!("{used:.1} {tu}"));
            let mean = (input.t + t2) / 2.0 + input.thermometer_correction;
            if (mean - used).abs() > 1e-9 {
                o.assumptions.push(match input.t_unit {
                    TempUnit::C => "promedio de temperaturas redondeado a 0.1 °C, y una mitad exacta al par (MPMS 11.1 §11.1.5.4)".into(),
                    TempUnit::F => "promedio de temperaturas redondeado a 0.1 °F, y una mitad exacta al par (MPMS 11.1 §11.1.5.4; D1298 da el 0.1 en °C)".into(),
                });
            }
        }
    }
    let mut missing = Vec::new();
    for (key, label, name, x, unit) in [
        (
            "menisco",
            "Corrección de menisco",
            "sin corrección de menisco",
            input.meniscus,
            reading_unit.trim(),
        ),
        (
            "cert-hidrometro",
            "Certificado del hidrómetro",
            "sin certificado del hidrómetro",
            input.cert_correction,
            reading_unit.trim(),
        ),
        (
            "cert-termometro",
            "Certificado del termómetro",
            "sin certificado del termómetro",
            input.thermometer_correction,
            tu,
        ),
    ] {
        if a.text(key).is_none() {
            missing.push(name);
        } else {
            o.input(label, format!("{x} {unit}").trim_end().into());
            link_params.push((key, x.to_string()));
        }
    }
    if missing.len() == 3 {
        o.assumptions
            .push("sin corrección de menisco ni de certificados".into());
    } else {
        o.assumptions.extend(missing.into_iter().map(String::from));
    }
    // La pantalla Gravedad API es D1298, solo hidrómetro de vidrio: sin él no hay enlace.
    if input.glass_hydrometer {
        o.link = link::build(&link_params);
    }
    base_rows(&mut o, &r);
    o.rounded(
        "vcf_observada_a_base",
        &format!("VCF de la condición observada a {}", r.base.label()),
        r.vcf_observed_rounded,
        5,
        "",
    );
    o.text("subgrupo", "Subgrupo de MPMS 11.1", r.subgroup.label());
    let t_key = if t_unit == "°F" {
        "t_usada_f"
    } else {
        "t_usada_c"
    };
    o.raw(t_key, "Temperatura usada en el cálculo", r.t_used, t_unit);
    if let Some(s) = &r.d1298 {
        o.raw(
            "lectura_corregida",
            "Lectura corregida (menisco y certificado)",
            s.corrected_reading,
            "",
        );
        o.raw(
            "paso1_kgm3",
            "Paso 1, lectura en densidad",
            s.step1_kgm3,
            "kg/m³",
        );
        o.raw(
            "paso2_hyc",
            "Paso 2, corrección del vidrio (HYC)",
            s.step2_hyc,
            "",
        );
        o.raw(
            "paso3_kgm3",
            "Paso 3, densidad corregida por vidrio",
            s.step3_kgm3_hyc,
            "kg/m³",
        );
    }
    o.raw("api60_sin_redondear", "°API a 60 °F", r.api60, "°API");
    o.raw("dr60_sin_redondear", "DR 60/60 °F", r.dr60, "");
    o.raw(
        "d15_kgm3_sin_redondear",
        "Densidad a 15 °C",
        r.rho15,
        "kg/m³",
    );
    o.raw(
        "d20_kgm3_sin_redondear",
        "Densidad a 20 °C",
        r.rho20,
        "kg/m³",
    );
    o.raw(
        "d60_kgm3_sin_redondear",
        "Densidad a 60 °F",
        r.rho60,
        "kg/m³",
    );

    let tb = table(
        match input.kind {
            ReadingKind::Api => 5,
            ReadingKind::RelativeDensity => 23,
            ReadingKind::Density15 => 53,
            ReadingKind::Density20 => 59,
        },
        input.group,
    );
    let table = if r.base == Base::F60 {
        format!("§11.1.6.2 (Tipo 2, {tb})")
    } else {
        format!("§11.1.7.2 (Tipo 2M, {tb})")
    };
    zone_warnings(&mut o, input.group, r.rho60, t_f, 0.0, "");
    if input.glass_hydrometer {
        o.norms = ("ASTM D1298", " · API MPMS 11.1");
    }
    o.standard = if input.glass_hydrometer {
        format!("ASTM D1298-24 §10.1 a §10.4 + API MPMS 11.1-2004 {table}; reporte D1298 §11")
    } else {
        format!("API MPMS 11.1-2004 {table}, sin corrección de vidrio, a 0 psig")
    };
    if let Some(d) = r.t_spread_c.filter(|d| *d > T_SPREAD_LIMIT_C + 1e-9) {
        o.warnings.push(format!(
            "Las dos temperaturas difieren {d:.2} °C, más de 0.05 °C: D1298-24 §9.2.13 pide repetir la medición"
        ));
    }
    Ok(o)
}

fn vcf(a: &Args) -> Result<Output, CliError> {
    let mut o = Output::default();
    let g = group(a)?;
    let given: Vec<(&str, f64)> = ["api", "dr", "d60", "d15", "d20"]
        .into_iter()
        .filter_map(|k| a.number(k).transpose().map(|v| v.map(|x| (k, x))))
        .collect::<Result<_, _>>()?;
    let [(key, x)] = given[..] else {
        return Err(CliError::Usage(
            "da una sola densidad: --api, --dr, --d60, --d15 o --d20".into(),
        ));
    };
    let own_base = match key {
        "d15" => Base::C15,
        "d20" => Base::C20,
        _ => Base::F60,
    };
    let base = a.choice("base", &BASES)?.unwrap_or(own_base);
    let (t, t_unit) = (a.required("t")?, a.required_choice("ut", &TEMP_UNITS)?);
    let (p, p_unit) = pressure(a, &mut o.warnings)?;
    let alpha = a.number("alfa60")?;
    let vol = volume(a)?;
    a.finish()?;

    let rho60 = match (key, own_base.celsius()) {
        ("api", _) => {
            if x <= -131.5 {
                return Err(CliError::Usage("--api debe ser mayor que −131.5".into()));
            }
            m::api_to_kgm3(x)
        }
        ("dr", _) => m::dr_to_kgm3(x),
        (_, Some(bc)) => {
            // Densidad a 15/20 °C → ρ60 (§11.1.7.1): los cálculos métricos pasan por 60 °F.
            let b = m::type2(x, m::c_to_f(bc), 0.0, g, alpha)?;
            check_convergence(
                b.converged,
                (x - b.rho60 * b.factors.ctpl).abs(),
                g,
                &mut o.warnings,
            )?;
            b.rho60
        }
        _ => x,
    };
    let v = match alpha {
        None => calculator::volume_correction(&VcfInput {
            rho60,
            group: g,
            t,
            t_unit,
            p,
            p_unit,
            base,
        })?,
        Some(al) => special_vcf(
            rho60,
            t_unit.to_f(t),
            p_unit.to_psig(p.max(0.0)),
            g,
            al,
            base,
        )?,
    };
    let (label, unit) = match key {
        "api" => ("Gravedad API a 60 °F", " °API"),
        "dr" => ("Densidad relativa 60/60 °F", ""),
        "d15" => ("Densidad a 15 °C", " kg/m³"),
        "d20" => ("Densidad a 20 °C", " kg/m³"),
        _ => ("Densidad a 60 °F", " kg/m³"),
    };
    o.main = if vol.is_some() { "v_base" } else { "ctpl" };
    o.input(label, format!("{x}{unit}"));
    note_liquid(a, g, alpha, (t, t_unit), (p, p_unit), &mut o);
    o.input("Base", base.label().into());
    if a.text("base").is_none() {
        o.assumptions
            .push(format!("base de {}, la de la densidad dada", base.label()));
    }
    if let Some((x, uv)) = vol {
        o.input("Volumen a t y P", format!("{x} {uv}").trim_end().into());
        volume_rows(&mut o, base, calculator::volume_at_base(x, v.ctpl)?, uv);
    }
    o.rounded(
        "ctpl",
        &format!("VCF (CTPL) a {}", base.label()),
        v.ctpl_rounded,
        5,
        "",
    );
    o.rounded(
        "d_tp_kgm3",
        "Densidad a t y P",
        report::kgm3(v.rho_tp),
        1,
        "kg/m³",
    );
    o.text("subgrupo", "Subgrupo de MPMS 11.1", v.subgroup.label());
    o.raw("ctl_sin_redondear", "CTL", v.ctl, "");
    o.raw("cpl_sin_redondear", "CPL", v.cpl, "");
    o.raw("ctpl_sin_redondear", "CTPL", v.ctpl, "");
    o.raw("fp_1e5_psi", "Fp", v.fp_psi, "×10⁻⁵ 1/psi");
    o.raw("d60_kgm3_sin_redondear", "Densidad a 60 °F", rho60, "kg/m³");
    o.raw(
        "d_tp_kgm3_sin_redondear",
        "Densidad a t y P",
        v.rho_tp,
        "kg/m³",
    );
    if alpha.is_none() {
        zone_warnings(&mut o, g, rho60, v.t_f, v.p_psig, "");
        let mut q = vec![
            ("pantalla", "vcf".to_string()),
            (key, x.to_string()),
            ("t", t.to_string()),
            ("ut", key_of(&TEMP_UNITS, &t_unit)),
            ("p", p.max(0.0).to_string()),
            ("up", key_of(&PRESSURE_UNITS, &p_unit)),
            ("grupo", key_of(&GROUPS, &g)),
            ("base", key_of(&BASES, &base)),
        ];
        q.extend(vol.map(|(x, _)| ("v", x.to_string())));
        o.link = link::build(&q);
    }
    // Las tablas son de temperatura y solo existen con la densidad y el volumen a la misma base.
    let tb = match (key, base) {
        _ if alpha.is_some() => None,
        ("api", Base::F60) => Some(6),
        ("dr", Base::F60) => Some(24),
        ("d15", Base::C15) => Some(54),
        ("d20", Base::C20) => Some(60),
        _ => None,
    }
    .map_or(String::new(), |n| {
        let only = if v.p_psig > 0.0 { " para el CTL" } else { "" };
        format!(", {}{only}", table(n, g))
    });
    o.standard = match (base, own_base) {
        (Base::F60, Base::F60) => format!("API MPMS 11.1-2004 §11.1.6.1 (Tipo 1{tb})"),
        _ => format!("API MPMS 11.1-2004 §11.1.7.1 (Tipo 1M{tb}), por 60 °F según §11.1.3.6"),
    } + "; redondeo §11.1.5.4";
    if vol.is_some() {
        o.standard += "; volumen con el CTPL sin redondear (Adenda 2, 2019)";
    }
    Ok(o)
}

/// Datos comunes de `vcf` y `linea`: temperatura, presión y grupo o α60.
fn note_liquid(
    a: &Args,
    g: Group,
    alpha: Option<f64>,
    (t, t_unit): (f64, TempUnit),
    (p, p_unit): (f64, PressureUnit),
    o: &mut Output,
) {
    o.input("Temperatura", format!("{t} {}", temp_label(t_unit)));
    note_pressure(a, p, p_unit, o);
    match alpha {
        Some(x) => o.input("α60 dado", format!("{x} 1/°F")),
        None => note_group(a, g, o),
    }
}

/// Aplicación especial (tablas C): `volume_correction` no recibe α60, el Tipo 1 sí.
fn special_vcf(
    rho60: f64,
    t_f: f64,
    p_psig: f64,
    group: Group,
    alpha: f64,
    base: Base,
) -> Result<calculator::Vcf, CliError> {
    if !(230e-6..=930e-6).contains(&alpha) {
        return Err(api_core::OutOfRange(api_core::RangeError::Alpha60).into());
    }
    if !(rho60.is_finite() && rho60 > 0.0) {
        return Err(CliError::Usage("la densidad debe ser positiva".into()));
    }
    m::check_t_p(t_f, p_psig)?;
    let alt = m::type1(rho60, t_f, p_psig, group, Some(alpha))?;
    let ctl_base = match base.celsius() {
        None => 1.0,
        Some(bc) => m::type1(rho60, m::c_to_f(bc), 0.0, group, Some(alpha))?.ctl,
    };
    let ctl = alt.ctl / ctl_base;
    let ctpl = ctl * alt.cpl;
    Ok(calculator::Vcf {
        ctl,
        cpl: alt.cpl,
        ctpl,
        ctpl_rounded: report::factor(ctpl),
        fp_psi: alt.fp_psi,
        subgroup: alt.subgroup,
        rho_tp: alt.rho_tp,
        t_f,
        p_psig,
        ctl_base: base.celsius().map(|_| ctl_base),
        alt,
    })
}

/// Condición del medidor: temperatura y presión manométrica, en las unidades de la densidad.
fn meter(a: &Args) -> Result<Option<(f64, f64)>, CliError> {
    match (a.number("tm")?, a.number("pm")?) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(CliError::Usage(
            "falta --tm (temperatura del medidor)".into(),
        )),
        (Some(_), Some(_)) if a.text("up").is_none() => {
            Err(CliError::Usage("falta --up (psig, kpa o bar)".into()))
        }
        (Some(t), p) => Ok(Some((t, p.unwrap_or(0.0)))),
    }
}

fn line(a: &Args) -> Result<Output, CliError> {
    let mut o = Output::default();
    let g = group(a)?;
    let unit = a.required_choice("tipo", &LINE_UNITS)?;
    let x = a.required("valor")?;
    let (t, t_unit) = (a.required("t")?, a.required_choice("ut", &TEMP_UNITS)?);
    let base = a.required_choice("base", &BASES)?;
    let (p, p_unit) = pressure(a, &mut o.warnings)?;
    let alpha = a.number("alfa60")?;
    let meter = meter(a)?;
    let vol = volume(a)?;
    let at_meter = a.choice("ven", &[("densidad", false), ("medidor", true)])?;
    a.finish()?;
    match (vol, meter, at_meter) {
        (None, _, Some(_)) => return Err(CliError::Usage("--ven va con --v".into())),
        (Some(_), None, Some(true)) => {
            return Err(CliError::Usage(
                "falta --tm (temperatura del medidor)".into(),
            ));
        }
        (Some(_), Some(_), None) => {
            return Err(CliError::Usage(
                "falta --ven: densidad o medidor, donde se midió el volumen".into(),
            ));
        }
        _ => {}
    }
    let at_meter = at_meter.unwrap_or(false);
    let rho_obs = match unit {
        LineUnit::Api if x <= -131.5 => {
            return Err(CliError::Usage(
                "--valor en °API debe ser mayor que −131.5".into(),
            ));
        }
        LineUnit::Api => m::api_to_kgm3(x),
        LineUnit::Dr => m::dr_to_kgm3(x),
        LineUnit::Kgm3 => x,
    };
    let t_f = t_unit.to_f(t);
    let r = m::type2(rho_obs, t_f, p_unit.to_psig(p.max(0.0)), g, alpha)?;
    let residual = (rho_obs - r.rho60 * r.factors.ctpl).abs();
    check_convergence(r.converged, residual, g, &mut o.warnings)?;
    let ctl_at = |t: f64| m::type1(r.rho60, t, 0.0, g, alpha).map(|x| x.ctl);
    let ctl_base = match base.celsius() {
        None => 1.0,
        Some(bc) => ctl_at(m::c_to_f(bc))?,
    };
    let (rho15, rho20) = (r.rho60 * ctl_at(59.0)?, r.rho60 * ctl_at(68.0)?);
    let ctpl = r.factors.ctl / ctl_base * r.factors.cpl;
    let (api, dr) = (m::kgm3_to_api(r.rho60), m::kgm3_to_dr(r.rho60));

    // Del ρ60 sin redondear a la condición del medidor (Tipo 3, §11.1.6.3, y 3M, §11.1.7.3).
    let at_m = match meter {
        None => None,
        Some((tm, pm)) => {
            let (tm_f, pm_psig) = (t_unit.to_f(tm), p_unit.to_psig(pm.max(0.0)));
            m::check_t_p(tm_f, pm_psig)?;
            if pm < 0.0 {
                o.warnings.push(
                    "Presión del medidor negativa: se toma 0 psig (MPMS 11.1 §11.1.6.1)".into(),
                );
            }
            let f = m::type1(r.rho60, tm_f, pm_psig, g, alpha)?;
            Some((f.ctl / ctl_base * f.cpl, f, tm_f, pm_psig))
        }
    };
    let (label, unit_label) = match unit {
        LineUnit::Api => ("Lectura observada", " °API"),
        LineUnit::Dr => ("Densidad relativa observada", ""),
        LineUnit::Kgm3 => ("Densidad observada", " kg/m³"),
    };
    o.main = match (vol, meter, base) {
        (Some(_), ..) => "v_base",
        (None, Some(_), _) => "ctpl_medidor",
        (None, None, Base::F60) => "api60",
        (None, None, Base::C15) => "d15_kgm3",
        (None, None, Base::C20) => "d20_kgm3",
    };
    o.input(label, format!("{x}{unit_label}"));
    note_liquid(a, g, alpha, (t, t_unit), (p, p_unit), &mut o);
    if let Some((tm, pm)) = meter {
        o.input(
            "Temperatura del medidor",
            format!("{tm} {}", temp_label(t_unit)),
        );
        if a.text("pm").is_some() {
            o.input(
                "Presión manométrica del medidor",
                format!("{pm} {}", pressure_label(p_unit)),
            );
        } else {
            o.assumptions
                .push("presión manométrica del medidor de 0 psig".into());
        }
    }
    o.input("Base", base.label().into());
    if let Some((v, uv)) = vol {
        let place = if at_meter {
            "Volumen en el medidor"
        } else {
            "Volumen donde se midió la densidad"
        };
        o.input(place, format!("{v} {uv}").trim_end().into());
        let own = if at_meter {
            at_m.as_ref().map_or(ctpl, |x| x.0)
        } else {
            ctpl
        };
        let vb = calculator::volume_at_base(v, own)?;
        volume_rows(&mut o, base, vb, uv);
        if let Some((cm, ..)) = &at_m {
            let (key, label, c) = if at_meter {
                ("v_densidad", "Volumen donde se midió la densidad", ctpl)
            } else {
                ("v_medidor", "Volumen en el medidor", *cm)
            };
            o.rounded(key, label, calculator::volume_from_base(vb, c)?, 3, uv);
        }
    }
    if let Some((c, f, ..)) = &at_m {
        o.rounded(
            "ctpl_medidor",
            &format!("VCF (CTPL) del medidor a {}", base.label()),
            report::factor(*c),
            5,
            "",
        );
        o.rounded(
            "d_medidor_kgm3",
            "Densidad en el medidor",
            report::kgm3(f.rho_tp),
            1,
            "kg/m³",
        );
    }
    o.rounded("api60", "Gravedad API a 60 °F", report::api(api), 1, "°API");
    o.rounded("dr60", "Densidad relativa 60/60 °F", report::dr(dr), 4, "");
    o.rounded(
        "d15_kgm3",
        "Densidad a 15 °C",
        report::kgm3(rho15),
        1,
        "kg/m³",
    );
    o.rounded(
        "d20_kgm3",
        "Densidad a 20 °C",
        report::kgm3(rho20),
        1,
        "kg/m³",
    );
    o.rounded(
        "d60_kgm3",
        "Densidad a 60 °F",
        report::kgm3(r.rho60),
        1,
        "kg/m³",
    );
    o.rounded(
        "ctpl",
        &format!("VCF (CTPL) a {}", base.label()),
        report::factor(ctpl),
        5,
        "",
    );
    o.text(
        "subgrupo",
        "Subgrupo de MPMS 11.1",
        r.factors.subgroup.label(),
    );
    o.raw("ctl_sin_redondear", "CTL", r.factors.ctl / ctl_base, "");
    o.raw("cpl_sin_redondear", "CPL", r.factors.cpl, "");
    o.raw("ctpl_sin_redondear", "CTPL", ctpl, "");
    o.raw("api60_sin_redondear", "°API a 60 °F", api, "°API");
    o.raw("dr60_sin_redondear", "DR 60/60 °F", dr, "");
    o.raw("d15_kgm3_sin_redondear", "Densidad a 15 °C", rho15, "kg/m³");
    o.raw("d20_kgm3_sin_redondear", "Densidad a 20 °C", rho20, "kg/m³");
    o.raw(
        "d60_kgm3_sin_redondear",
        "Densidad a 60 °F",
        r.rho60,
        "kg/m³",
    );
    if let Some((c, f, ..)) = &at_m {
        o.raw(
            "ctl_medidor_sin_redondear",
            "CTL del medidor",
            f.ctl / ctl_base,
            "",
        );
        o.raw("cpl_medidor_sin_redondear", "CPL del medidor", f.cpl, "");
        o.raw("ctpl_medidor_sin_redondear", "CTPL del medidor", *c, "");
        o.raw(
            "d_medidor_kgm3_sin_redondear",
            "Densidad en el medidor",
            f.rho_tp,
            "kg/m³",
        );
    }
    if alpha.is_none() {
        zone_warnings(&mut o, g, r.rho60, t_f, p_unit.to_psig(p.max(0.0)), "");
        if let Some((_, _, tm_f, pm_psig)) = &at_m {
            zone_warnings(&mut o, g, r.rho60, *tm_f, *pm_psig, "En el medidor: ");
        }
        let mut q = vec![
            ("pantalla", "linea".to_string()),
            ("tipo", key_of(&LINE_UNITS, &unit)),
            ("valor", x.to_string()),
            ("t", t.to_string()),
            ("ut", key_of(&TEMP_UNITS, &t_unit)),
            ("p", p.max(0.0).to_string()),
            ("up", key_of(&PRESSURE_UNITS, &p_unit)),
            ("grupo", key_of(&GROUPS, &g)),
            ("base", key_of(&BASES, &base)),
        ];
        if let Some((tm, pm)) = meter {
            q.push(("tm", tm.to_string()));
            q.push(("pm", pm.max(0.0).to_string()));
        }
        if let Some((v, _)) = vol {
            q.push(("v", v.to_string()));
            q.push(("ven", if at_meter { "medidor" } else { "densidad" }.into()));
        }
        o.link = link::build(&q);
    }
    let tb = match (unit, base) {
        _ if alpha.is_some() || p > 0.0 => None,
        (LineUnit::Api, Base::F60) => Some(5),
        (LineUnit::Dr, Base::F60) => Some(23),
        (LineUnit::Kgm3, Base::C15) => Some(53),
        (LineUnit::Kgm3, Base::C20) => Some(59),
        _ => None,
    }
    .map_or(String::new(), |n| format!(", {}", table(n, g)));
    let three = |s: &str| {
        if meter.is_some() {
            format!(" y {s}")
        } else {
            String::new()
        }
    };
    o.standard = if base == Base::F60 {
        format!(
            "API MPMS 11.1-2004 §11.1.6.2 (Tipo 2{tb}){}, sin corrección de vidrio",
            three("§11.1.6.3 (Tipo 3)")
        )
    } else {
        format!(
            "API MPMS 11.1-2004 §11.1.7.2 (Tipo 2M{tb}){}, sin corrección de vidrio",
            three("§11.1.7.3 (Tipo 3M)")
        )
    };
    if vol.is_some() {
        o.standard += "; volumen con el CTPL sin redondear (Adenda 2, 2019)";
    }
    Ok(o)
}

/// D1298-24 Ec. 10: hidrómetro calibrado a una temperatura distinta de la de referencia.
fn calibration(a: &Args) -> Result<Output, CliError> {
    let (rho, t_cal, r) = (
        a.required("densidad")?,
        a.required("t-cal")?,
        a.required("ref")?,
    );
    a.finish()?;
    let x = api_core::d1298::calibration_temperature_correction(rho, t_cal, r);
    let mut o = Output {
        main: "d_ref_kgm3",
        ..Output::default()
    };
    o.input("Densidad leída", format!("{rho} kg/m³"));
    o.input("Temperatura de calibración", format!("{t_cal} °C"));
    o.input("Temperatura de referencia", format!("{r} °C"));
    o.rounded(
        "d_ref_kgm3",
        &format!("Densidad con referencia a {r} °C"),
        report::kgm3(x),
        1,
        "kg/m³",
    );
    o.raw("d_ref_kgm3_sin_redondear", "Densidad", x, "kg/m³");
    o.standard = "ASTM D1298-24 §10, Ec. 10".into();
    o.norms = ("ASTM D1298", "");
    Ok(o)
}
