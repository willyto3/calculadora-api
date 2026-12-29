//! Pantalla Gas natural (API MPMS 14.5, GPA 2172): poder calorífico bruto, densidad relativa,
//! compresibilidad y contenido de líquidos a partir de la composición, fracción pesada C6+ y paso
//! de un poder calorífico entre seco y húmedo. Las propiedades de los componentes las escribe
//! quien calcula: salen de GPA 2145.

use crate::conv::Row;
use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, localize_cite, named_lines, need,
    need_nonneg, need_pos, opt_pos, pick, row, step, with_cite,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms14_5 as c;
use api_core::norm::Norm;

const GAS: &[&str] = &["gas"];
const TABLE: &[&str] = &["gas", "c6"];
const WET: &[&str] = &["humedad"];

static FIELDS: [Field; 13] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            (
                "gas",
                [
                    "Propiedades del gas",
                    "Properties of the gas",
                    "Propriedades do gás",
                ],
            ),
            (
                "c6",
                [
                    "Fracción pesada (C6+)",
                    "Heavy fraction (C6+)",
                    "Fração pesada (C6+)",
                ],
            ),
            (
                "humedad",
                [
                    "Poder calorífico seco o húmedo",
                    "Dry or wet heating value",
                    "Poder calorífico seco ou úmido",
                ],
            ),
        ],
        &[],
    ),
    Field::choice(
        "u",
        ["Unidades", "Units", "Unidades"],
        &[
            (
                "usc",
                [
                    "Btu/ft³ a 14,696 psia y 60 °F",
                    "Btu/ft³ at 14.696 psia and 60 °F",
                    "Btu/ft³ a 14,696 psia e 60 °F",
                ],
            ),
            (
                "si",
                [
                    "MJ/m³ a 101,325 kPa y 15 °C",
                    "MJ/m³ at 101.325 kPa and 15 °C",
                    "MJ/m³ a 101,325 kPa e 15 °C",
                ],
            ),
        ],
        &[],
    ),
    Field::named(
        "comp",
        [
            "Componentes: nombre, % mol, Hv, G, b y relación gas/líquido",
            "Components: name, mol %, Hv, G, b and gas/liquid ratio",
            "Componentes: nome, % mol, Hv, G, b e relação gás/líquido",
        ],
        TABLE,
    )
    .hint([
        "Un renglón por componente, sin el agua, con sus propiedades de GPA 2145 como gas ideal: poder calorífico (Hv), densidad relativa (G) y factor de suma (b). La relación gas/líquido (ft³/gal o m³/m³) es opcional y da los líquidos.",
        "One line per component, without water, with its GPA 2145 properties as ideal gas: heating value (Hv), relative density (G) and summation factor (b). The gas/liquid ratio (ft³/gal or m³/m³) is optional and gives the liquids.",
        "Uma linha por componente, sem a água, com as propriedades de GPA 2145 como gás ideal: poder calorífico (Hv), densidade relativa (G) e fator de soma (b). A relação gás/líquido (ft³/gal ou m³/m³) é opcional e dá os líquidos.",
    ]),
    Field::num(
        "hv",
        [
            "Poder calorífico (Btu/ft³ o MJ/m³)",
            "Heating value (Btu/ft³ or MJ/m³)",
            "Poder calorífico (Btu/ft³ ou MJ/m³)",
        ],
        WET,
    ),
    Field::choice(
        "paso",
        ["Se pasa de", "Convert from", "Passa de"],
        &[
            ("seco", ["Seco a húmedo", "Dry to wet", "Seco a úmido"]),
            ("humedo", ["Húmedo a seco", "Wet to dry", "Úmido a seco"]),
        ],
        WET,
    )
    .narrow(),
    Field::opt(
        "pb",
        [
            "Presión base (psia o kPa)",
            "Base pressure (psia or kPa)",
            "Pressão base (psia ou kPa)",
        ],
        &["gas", "humedad"],
    ),
    Field::choice(
        "agua",
        ["Agua en el gas", "Water in the gas", "Água no gás"],
        &[
            ("seco", ["Seco", "Dry", "Seco"]),
            (
                "base",
                ["Saturado, base", "Saturated, base", "Saturado, base"],
            ),
            (
                "flujo",
                ["Saturado, flujo", "Saturated, flow", "Saturado, fluxo"],
            ),
            (
                "lb",
                ["Medida, lb/MMft³", "Measured, lb/MMft³", "Medida, lb/MMft³"],
            ),
            ("mol", ["Medida, % mol", "Measured, mol %", "Medida, % mol"]),
        ],
        GAS,
    )
    .narrow()
    .hint([
        "Presión base vacía: 14,696 psia, o 101,325 kPa en SI. La composición siempre va en base seca, como la da el cromatógrafo.",
        "Blank base pressure: 14.696 psia, or 101.325 kPa in SI. The composition is always on a dry basis, as the chromatograph gives it.",
        "Pressão base vazia: 14,696 psia, ou 101,325 kPa em SI. A composição vai sempre em base seca, como a dá o cromatógrafo.",
    ]),
    Field::choice(
        "agua2",
        ["Agua en el gas", "Water in the gas", "Água no gás"],
        &[
            (
                "base",
                ["Saturado, base", "Saturated, base", "Saturado, base"],
            ),
            (
                "lb",
                ["Medida, lb/MMft³", "Measured, lb/MMft³", "Medida, lb/MMft³"],
            ),
        ],
        WET,
    )
    .narrow(),
    Field::num(
        "tf",
        [
            "Temperatura de flujo (°F)",
            "Flowing temperature (°F)",
            "Temperatura de escoamento (°F)",
        ],
        GAS,
    )
    .signed()
    .when("agua", &["flujo"]),
    Field::num(
        "pf",
        [
            "Presión de flujo (psia)",
            "Flowing pressure (psia)",
            "Pressão de escoamento (psia)",
        ],
        GAS,
    )
    .when("agua", &["flujo"]),
    Field::num(
        "lb",
        [
            "Agua medida (lb/MMft³)",
            "Measured water (lb/MMft³)",
            "Água medida (lb/MMft³)",
        ],
        GAS,
    )
    .when("agua", &["lb"]),
    Field::num(
        "mol",
        [
            "Agua medida (% mol)",
            "Measured water (mol %)",
            "Água medida (% mol)",
        ],
        GAS,
    )
    .when("agua", &["mol"]),
    Field::num(
        "lb2",
        [
            "Agua medida (lb/MMft³)",
            "Measured water (lb/MMft³)",
            "Água medida (lb/MMft³)",
        ],
        WET,
    )
    .when("agua2", &["lb"]),
];

fn units(f: &ModForm) -> c::Units {
    if f.get("u") == "si" {
        c::Units::Si
    } else {
        c::Units::Usc
    }
}

fn problem(lang: Lang, e: c::Problem) -> Problem {
    let (section, text): (&str, T3) = match e {
        c::Problem::Data => (
            "§7",
            [
                "Revisa los datos: ninguno puede ser negativo y la composición debe sumar más de cero.",
                "Check the data: none can be negative and the composition must add up to more than zero.",
                "Confira os dados: nenhum pode ser negativo e a composição deve somar mais que zero.",
            ],
        ),
        c::Problem::Water => (
            "§7.1",
            [
                "Con esa agua no queda gas: revisa la cantidad y la presión.",
                "That much water leaves no gas: check the amount and the pressure.",
                "Com essa água não sobra gás: confira a quantidade e a pressão.",
            ],
        ),
        c::Problem::Temperature => (
            "Anexo C",
            [
                "La temperatura de flujo debe estar entre -40 y 340 °F, donde vale la correlación del agua.",
                "The flowing temperature must be between -40 and 340 °F, where the water correlation holds.",
                "A temperatura de escoamento deve estar entre -40 e 340 °F, onde vale a correlação da água.",
            ],
        ),
        c::Problem::Units => (
            "Anexo C",
            [
                "El agua al fluir y en lb/MMft³ va solo en Btu/ft³ y psia. En SI, escribe el agua en % mol o elige saturado a la base.",
                "Water at flowing conditions or in lb/MMft³ works only in Btu/ft³ and psia. In SI, type the water in mol % or choose saturated at base.",
                "A água ao escoar e em lb/MMft³ vale só em Btu/ft³ e psia. Em SI, digite a água em % mol ou escolha saturado na base.",
            ],
        ),
        c::Problem::Compressibility => (
            "§7.3",
            [
                "La compresibilidad sale cero o negativa: revisa el factor b y la presión base.",
                "The compressibility comes out zero or negative: check factor b and the base pressure.",
                "A compressibilidade sai zero ou negativa: confira o fator b e a pressão base.",
            ],
        ),
    };
    Problem::Bad(with_cite(
        lang,
        Norm::Mpms14_5.at(section),
        pick(lang, &text),
    ))
}

struct Line {
    name: String,
    component: c::Component,
}

/// Los componentes escritos: nombre, % mol, Hv, G, b y, si se quiere, la relación.
fn components(f: &ModForm, lang: Lang) -> Result<Vec<Line>, Problem> {
    let lines = named_lines(f.get("comp"))?;
    if lines.is_empty() {
        return Err(Problem::Missing("comp"));
    }
    lines
        .into_iter()
        .enumerate()
        .map(|(i, (name, v))| {
            let k = i + 1;
            if !(4..=5).contains(&v.len()) {
                return Err(Problem::Bad(match lang {
                    Lang::Es => format!(
                        "El renglón {k} trae {} números: van % mol, Hv, G, b y, si la tienes, la relación gas/líquido.",
                        v.len()
                    ),
                    Lang::En => format!(
                        "Line {k} has {} numbers: it takes mol %, Hv, G, b and, if you have it, the gas/liquid ratio.",
                        v.len()
                    ),
                    Lang::Pt => format!(
                        "A linha {k} traz {} números: vão % mol, Hv, G, b e, se você tiver, a relação gás/líquido.",
                        v.len()
                    ),
                }));
            }
            Ok(Line {
                name: if name.is_empty() {
                    format!("{} {k}", pick(lang, &["Componente", "Component", "Componente"]))
                } else {
                    name
                },
                component: c::Component {
                    x: v[0] / 100.0,
                    hv: v[1],
                    g: v[2],
                    b: v[3],
                    ratio: v.get(4).copied(),
                },
            })
        })
        .collect()
}

fn base_pressure(f: &ModForm) -> Result<f64, Problem> {
    Ok(opt_pos(f, "pb")?.unwrap_or(units(f).standard_pressure()))
}

fn water(f: &ModForm) -> Result<c::Water, Problem> {
    Ok(match f.get("agua") {
        "base" => c::Water::SaturatedAtBase,
        "flujo" => c::Water::SaturatedAt {
            t: need(f, "tf")?,
            p: need_pos(f, "pf")?,
        },
        "lb" => c::Water::Pounds(need_nonneg(f, "lb")?),
        "mol" => c::Water::Fraction(need_nonneg(f, "mol")? / 100.0),
        _ => c::Water::Dry,
    })
}

fn gas(f: &ModForm, lang: Lang) -> Result<(Vec<Line>, f64, c::Gas), Problem> {
    let lines = components(f, lang)?;
    let pb = base_pressure(f)?;
    let list: Vec<_> = lines.iter().map(|l| l.component).collect();
    let g = c::gas(units(f), &list, pb, water(f)?).map_err(|e| problem(lang, e))?;
    Ok((lines, pb, g))
}

/// El factor de Anexo C y la fracción de agua.
fn moisture(f: &ModForm, lang: Lang) -> Result<(f64, f64, f64), Problem> {
    let u = units(f);
    let hv = need_pos(f, "hv")?;
    let pb = base_pressure(f)?;
    let w = if f.get("agua2") == "lb" {
        c::Water::Pounds(need_nonneg(f, "lb2")?)
    } else {
        c::Water::SaturatedAtBase
    };
    let d = if f.get("paso") == "humedo" {
        c::Direction::WetToDry
    } else {
        c::Direction::DryToWet
    };
    let bad = |e| problem(lang, e);
    let k = c::moisture_factor(u, w, pb, d).map_err(bad)?;
    let (x, _) = c::water_fraction(u, w, pb).map_err(bad)?;
    Ok((hv, k, x))
}

/// Unidad y decimales del poder calorífico, y unidad de los líquidos y de la presión.
fn names(u: c::Units) -> (&'static str, usize, &'static str, &'static str) {
    match u {
        c::Units::Usc => ("Btu/ft³", 1, "gal/Mft³", "psia"),
        c::Units::Si => ("MJ/m³", 3, "m³/1000 m³", "kPa"),
    }
}

/// Un renglón redondeado a `d` decimales, mitad hacia arriba.
fn dec(lang: Lang, label: &str, x: f64, d: usize) -> Row {
    row(lang, label, r(x, 10f64.powi(-(d as i32))), d, x, d + 3)
}

const HV: T3 = [
    "Poder calorífico bruto, Hv/Z",
    "Gross heating value, Hv/Z",
    "Poder calorífico bruto, Hv/Z",
];
const IDEAL: T3 = [
    "Poder calorífico ideal, Hv",
    "Ideal heating value, Hv",
    "Poder calorífico ideal, Hv",
];
const G: T3 = [
    "Densidad relativa real (G)",
    "Real relative density (G)",
    "Densidade relativa real (G)",
];
const GI: T3 = [
    "Densidad relativa ideal",
    "Ideal relative density",
    "Densidade relativa ideal",
];
const Z: T3 = [
    "Compresibilidad (Z)",
    "Compressibility (Z)",
    "Compressibilidade (Z)",
];
const SUM_B: T3 = [
    "Suma de factores (Σx·b)",
    "Summation factor (Σx·b)",
    "Soma de fatores (Σx·b)",
];
const Z_AIR: T3 = [
    "Compresibilidad del aire",
    "Compressibility of air",
    "Compressibilidade do ar",
];
const WATER: T3 = ["Agua (% mol)", "Water (mol %)", "Água (% mol)"];
const RATIO: T3 = [
    "Relación gas/líquido",
    "Gas/liquid ratio",
    "Relação gás/líquido",
];

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    match f.get("modo") {
        "c6" => compute_heavy(f, lang),
        "humedad" => compute_moisture(f, lang),
        _ => compute_gas(f, lang),
    }
}

fn compute_gas(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let (lines, pb, x) = gas(f, lang)?;
    let u = units(f);
    let (uh, dh, ul, up) = names(u);
    let base = match (lang, u) {
        (Lang::En, c::Units::Usc) => format!("At {pb} psia and 60 °F"),
        (Lang::En, c::Units::Si) => format!("At {pb} kPa and 15 °C"),
        (Lang::Es, c::Units::Usc) => format!("A {} {up} y 60 °F", n(lang, pb.to_string())),
        (Lang::Es, c::Units::Si) => format!("A {} {up} y 15 °C", n(lang, pb.to_string())),
        (Lang::Pt, c::Units::Usc) => format!("A {} {up} e 60 °F", n(lang, pb.to_string())),
        (Lang::Pt, c::Units::Si) => format!("A {} {up} e 15 °C", n(lang, pb.to_string())),
    };
    let ideal = x.hv * x.z;
    let mut first = Block {
        title: base,
        rows: vec![
            dec(lang, &format!("{} ({uh})", p(HV)), x.hv, dh),
            dec(lang, &format!("{} ({uh})", p(IDEAL)), ideal, dh),
            dec(lang, p(G), x.g, 4),
            dec(lang, p(Z), x.z, 4),
        ],
        notes: Vec::new(),
    };
    let sum = x.sum * 100.0;
    if (sum - 100.0).abs() > 0.0051 {
        let s = fx(lang, sum, 3);
        first.notes.push(match lang {
            Lang::Es => format!("La composición suma {s} %, no 100 %: normalízala antes, porque el resultado cambia en la misma proporción."),
            Lang::En => format!("The composition adds up to {s} %, not 100 %: normalize it first, because the result changes in the same proportion."),
            Lang::Pt => format!("A composição soma {s} %, não 100 %: normalize-a antes, porque o resultado muda na mesma proporção."),
        });
    }
    let mut rows = Vec::new();
    if let Some(w) = x.pounds.filter(|_| f.get("agua") == "flujo") {
        rows.push(dec(
            lang,
            p([
                "Agua que lleva (lb/MMft³)",
                "Water it carries (lb/MMft³)",
                "Água que leva (lb/MMft³)",
            ]),
            w,
            1,
        ));
    }
    if x.water > 0.0 {
        rows.push(dec(lang, p(WATER), x.water * 100.0, 3));
    }
    rows.push(dec(lang, p(GI), x.g_ideal, 4));
    rows.push(dec(lang, p(SUM_B), x.xb, 5));
    rows.push(dec(lang, p(Z_AIR), x.z_air, 4));
    let mut out = vec![
        first,
        block(
            lang,
            &["De dónde sale", "Where it comes from", "De onde sai"],
            rows,
        ),
    ];
    if let Some(total) = x.total_liquid() {
        let mut rows = vec![dec(lang, "Total", total, 3)];
        rows.extend(
            lines
                .iter()
                .zip(&x.liquids)
                .filter_map(|(l, v)| v.map(|v| dec(lang, &l.name, v, 3))),
        );
        if x.water > 0.0 {
            rows.push(dec(lang, p(["Agua", "Water", "Água"]), x.liquid_water, 3));
        }
        out.push(Block {
            title: format!(
                "{} ({ul})",
                p([
                    "Líquidos teóricos, por volumen de gas real",
                    "Theoretical liquids, per volume of real gas",
                    "Líquidos teóricos, por volume de gás real",
                ])
            ),
            rows,
            notes: Vec::new(),
        });
    }
    Ok(out)
}

fn heavy(f: &ModForm, lang: Lang) -> Result<(Vec<Line>, c::Component), Problem> {
    let lines = components(f, lang)?;
    let list: Vec<_> = lines.iter().map(|l| l.component).collect();
    let x = c::lump(&list).map_err(|e| problem(lang, e))?;
    Ok((lines, x))
}

const PER_LIQUID: T3 = [
    "Poder calorífico por volumen de líquido",
    "Heating value per volume of liquid",
    "Poder calorífico por volume de líquido",
];

fn compute_heavy(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let (_, x) = heavy(f, lang)?;
    let u = units(f);
    let (uh, dh, _, _) = names(u);
    let (ur, uv) = match u {
        c::Units::Usc => ("ft³/gal", "Btu/gal"),
        c::Units::Si => ("m³/m³", "MJ/m³"),
    };
    let mut rows = vec![
        dec(lang, &format!("{} ({uh})", p(IDEAL)), x.hv, dh),
        dec(lang, p(GI), x.g, 4),
        dec(
            lang,
            p([
                "Factor de suma (b)",
                "Summation factor (b)",
                "Fator de soma (b)",
            ]),
            x.b,
            4,
        ),
        dec(
            lang,
            p([
                "Masa molar (g/mol)",
                "Molar mass (g/mol)",
                "Massa molar (g/mol)",
            ]),
            x.g * c::M_AIR,
            2,
        ),
    ];
    if let Some(v) = x.ratio {
        rows.insert(3, dec(lang, &format!("{} ({ur})", p(RATIO)), v, 3));
        rows.push(dec(lang, &format!("{} ({uv})", p(PER_LIQUID)), x.hv * v, 0));
    }
    let mut b = block(
        lang,
        &[
            "Como un solo componente",
            "As a single component",
            "Como um só componente",
        ],
        rows,
    );
    b.notes.push(
        p([
            "Usa estos valores, sin redondear, en el renglón de C6+ de la composición. El reparto entre los pesados lo da un análisis extendido o un acuerdo.",
            "Use these values, unrounded, in the C6+ line of the composition. The split among the heavy ones comes from an extended analysis or an agreement.",
            "Use estes valores, sem arredondar, na linha de C6+ da composição. A divisão entre os pesados vem de uma análise estendida ou de um acordo.",
        ])
        .to_string(),
    );
    Ok(vec![b])
}

const FACTOR: T3 = ["Factor", "Factor", "Fator"];

fn compute_moisture(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let (hv, k, x) = moisture(f, lang)?;
    let (uh, dh, _, _) = names(units(f));
    Ok(vec![block(
        lang,
        &["Poder calorífico", "Heating value", "Poder calorífico"],
        vec![
            dec(lang, &format!("{} ({uh})", p(moisture_name(f))), hv * k, dh),
            dec(lang, p(FACTOR), k, 4),
            dec(lang, p(WATER), x * 100.0, 3),
        ],
    )])
}

fn moisture_name(f: &ModForm) -> T3 {
    if f.get("paso") == "humedo" {
        ["Seco", "Dry", "Seco"]
    } else {
        ["Húmedo", "Wet", "Úmido"]
    }
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    match f.get("modo") {
        "c6" => steps_heavy(f, lang),
        "humedad" => steps_moisture(f, lang),
        _ => steps_gas(f, lang),
    }
}

fn steps_gas(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let s = |s: &str| localize_cite(lang, &format!("MPMS 14.5 {s}"));
    let (lines, pb, x) = gas(f, lang).ok()?;
    let u = units(f);
    let (uh, dh, ul, up) = names(u);
    let count = match lang {
        Lang::Es => format!("{} componentes", lines.len()),
        Lang::En => format!("{} components", lines.len()),
        Lang::Pt => format!("{} componentes", lines.len()),
    };
    let std = format!("{} {up}", n(lang, u.standard_pressure().to_string()));
    let base = format!("Pb = {} {up}", n(lang, pb.to_string()));
    let mut out = vec![step(
        p([
            "Poder calorífico ideal del gas seco",
            "Ideal heating value of the dry gas",
            "Poder calorífico ideal do gás seco",
        ]),
        &s("§7.1"),
        format!("{count}; {std}"),
        x.hv_dry,
        dh + 3,
        uh,
    )];
    let water_step = match f.get("agua") {
        "flujo" => {
            let txt = |k: &str| n(lang, f.get(k).trim());
            out.push(step(
                p([
                    "Agua de un gas saturado al fluir",
                    "Water of a gas saturated at flowing conditions",
                    "Água de um gás saturado ao escoar",
                ]),
                &s("Anexo C.3"),
                format!("Tf = {} °F; Pf = {} psia", txt("tf"), txt("pf")),
                x.pounds?,
                4,
                "lb/MMft³",
            ));
            Some((
                "Anexo C.2",
                format!("{} lb/MMft³; {base}", fx(lang, x.pounds?, 3)),
            ))
        }
        "lb" => Some((
            "Anexo C.2",
            format!("{} lb/MMft³; {base}", n(lang, f.get("lb").trim())),
        )),
        "base" => Some((
            "§7.1",
            format!(
                "Pw = {} {up}; {base}",
                n(lang, u.water_vapor_pressure().to_string())
            ),
        )),
        "mol" => Some(("§7.1", format!("{} % mol", n(lang, f.get("mol").trim())))),
        _ => None,
    };
    let mut wet = String::new();
    if let Some((section, data)) = water_step {
        out.push(step(
            p([
                "Fracción molar del agua",
                "Mole fraction of water",
                "Fração molar da água",
            ]),
            &s(section),
            data,
            x.water,
            7,
            "",
        ));
        wet = format!("; xw = {}", fx(lang, x.water, 5));
        out.push(step(
            p([
                "Poder calorífico ideal con el agua",
                "Ideal heating value with the water",
                "Poder calorífico ideal com a água",
            ]),
            &s("§7.1"),
            format!("{} {uh}{wet}", fx(lang, x.hv_dry, dh + 1)),
            x.hv_ideal,
            dh + 3,
            uh,
        ));
    }
    let g = |v: f64| fx(lang, v, 5);
    out.push(step(
        p(GI),
        &s("§7.2"),
        format!("{count}{wet}"),
        x.g_ideal,
        7,
        "",
    ));
    out.push(step(
        p(SUM_B),
        &s("§7.3"),
        format!("{count}{wet}"),
        x.xb,
        8,
        "",
    ));
    out.push(step(
        p(Z),
        &s("§7.3"),
        format!("{base}; Σx·b = {}", fx(lang, x.xb, 6)),
        x.z,
        7,
        "",
    ));
    out.push(step(p(Z_AIR), &s("§7.3"), base.clone(), x.z_air, 7, ""));
    out.push(step(
        p(G),
        &s("§7.2"),
        format!(
            "{}; Z = {}; Z {} = {}",
            g(x.g_ideal),
            g(x.z),
            p(["aire", "air", "ar"]),
            g(x.z_air)
        ),
        x.g,
        7,
        "",
    ));
    out.push(step(
        p(HV),
        &s("§7.1"),
        format!(
            "{} {uh}; Z = {}; {base}; {std}",
            fx(lang, x.hv_ideal, dh + 1),
            g(x.z)
        ),
        x.hv,
        dh + 3,
        uh,
    ));
    if let Some(total) = x.total_liquid() {
        out.push(step(
            p([
                "Líquidos teóricos, total",
                "Theoretical liquids, total",
                "Líquidos teóricos, total",
            ]),
            &s("§7.4"),
            format!("{count}{wet}; Z = {}; {base}", g(x.z)),
            total,
            5,
            ul,
        ));
    }
    Some(out)
}

fn steps_heavy(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let s = localize_cite(lang, "MPMS 14.5 Anexo B, B.10");
    let (lines, x) = heavy(f, lang).ok()?;
    let (uh, dh, _, _) = names(units(f));
    let ur = match units(f) {
        c::Units::Usc => "ft³/gal",
        c::Units::Si => "m³/m³",
    };
    let list = |v: fn(&c::Component) -> f64, d: usize| {
        lines
            .iter()
            .map(|l| {
                format!(
                    "{} % × {}",
                    n(lang, format!("{}", r(l.component.x * 100.0, 1e-6))),
                    fx(lang, v(&l.component), d)
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    let mean = |t: T3| {
        format!(
            "{}, {}",
            p(t),
            p(["promedio molar", "mole average", "média molar"])
        )
    };
    let mut out = vec![
        step(&mean(IDEAL), &s, list(|c| c.hv, 1), x.hv, dh + 3, uh),
        step(&mean(GI), &s, list(|c| c.g, 4), x.g, 7, ""),
        step(
            &mean([
                "Factor de suma (b)",
                "Summation factor (b)",
                "Fator de soma (b)",
            ]),
            &s,
            list(|c| c.b, 4),
            x.b,
            7,
            "",
        ),
    ];
    if let Some(v) = x.ratio {
        out.push(step(
            p([
                "Relación gas/líquido, por la suma de los líquidos",
                "Gas/liquid ratio, by the sum of the liquids",
                "Relação gás/líquido, pela soma dos líquidos",
            ]),
            &s,
            list(|c| c.ratio.unwrap_or(0.0), 3),
            v,
            5,
            ur,
        ));
    }
    Some(out)
}

fn steps_moisture(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let (hv, k, x) = moisture(f, lang).ok()?;
    let u = units(f);
    let (uh, dh, _, up) = names(u);
    let pounds = f.get("agua2") == "lb";
    let s = localize_cite(
        lang,
        if pounds {
            "MPMS 14.5 Anexo C.2"
        } else {
            "MPMS 14.5 Anexo C.1"
        },
    );
    let base = format!("Pb = {} {up}", n(lang, base_pressure(f).ok()?.to_string()));
    let data = if pounds {
        format!("{} lb/MMft³; {base}", n(lang, f.get("lb2").trim()))
    } else {
        format!(
            "Pw = {} {up}; {base}",
            n(lang, u.water_vapor_pressure().to_string())
        )
    };
    Some(vec![
        step(
            p([
                "Fracción de vapor de agua",
                "Fraction of water vapor",
                "Fração de vapor de água",
            ]),
            &s,
            data,
            x,
            7,
            "",
        ),
        step(p(FACTOR), &s, format!("x = {}", fx(lang, x, 6)), k, 7, ""),
        step(
            p(moisture_name(f)),
            &s,
            format!("{} {uh}; {}", n(lang, hv.to_string()), fx(lang, k, 6)),
            hv * k,
            dh + 3,
            uh,
        ),
    ])
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    let s = match (f.get("modo"), f.get("agua")) {
        ("c6", _) => "Anexo B, B.10",
        ("humedad", _) => "Anexo C",
        (_, "flujo" | "lb") => "§7 y Anexo C",
        _ => "§7",
    };
    format!("API MPMS 14.5 (2009, R2020) {s}")
}

pub static SPEC: Spec = Spec {
    screen: Screen::Gas,
    title: ["Gas natural", "Natural gas", "Gás natural"],
    intro: [
        "Poder calorífico, densidad relativa, compresibilidad y líquidos de un gas a partir de su composición (GPA 2172).",
        "Heating value, relative density, compressibility and liquids of a gas from its composition (GPA 2172).",
        "Poder calorífico, densidade relativa, compressibilidade e líquidos de um gás a partir da sua composição (GPA 2172).",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "gas"),
        ("u", "usc"),
        ("agua", "seco"),
        ("paso", "seco"),
        ("agua2", "base"),
    ],
    steps,
};

/// B.3: gas saturado a la base, 14,696 psia y 60 °F. La composición de la norma tiene catorce
/// renglones; aquí los que no son metano ni etano van juntos en uno, que da lo mismo.
#[cfg(test)]
pub const B3: &str = "?pantalla=gas-natural&agua=base&comp=C1%2083.02%201010%200.5539%200.0116%2059.138%0AC2%207.45%201769.7%201.0382%200.0238%2037.488%0AOtros%209.53%202208.7366%201.70620%200.0356157%2037.6245";
/// B.6: saturado al fluir, 76 °F y 28 psia, con base de 14,65 psia.
#[cfg(test)]
pub const B6: &str = "?pantalla=gas-natural&agua=flujo&tf=76&pf=28&pb=14.65&comp=C1%2083.02%201010%200.5539%200.0116%2059.138%0AC2%207.45%201769.7%201.0382%200.0238%2037.488%0AOther%209.53%202208.7366%201.70620%200.0356157%2037.6245";
/// B.9: en SI, saturado a la base.
#[cfg(test)]
pub const B9: &str = "?pantalla=gas-natural&u=si&agua=base&comp=C1%2083.02%2037.706%200.5539%200.00442%20442.17%0AC2%207.45%2066.066%201.0382%200.0091%20281.4%0AOutros%209.53%2082.458034%201.70620%200.01357125%20281.45218";
/// B.10: C6+ repartido en 60 % de hexano, 30 % de heptano y 10 % de octano.
#[cfg(test)]
pub const B10: &str = "?pantalla=gas-natural&modo=c6&comp=n-hexano%2060%204755.9%202.9754%200.0776%2024.38%0An-heptano%2030%205502.6%203.4597%200.0951%2021.73%0An-octano%2010%206249%203.944%200.1128%2019.57";
/// Anexo C.1: 1015 Btu/ft³ saturado a 14,73 psia, a seco.
#[cfg(test)]
pub const C1: &str = "?pantalla=gas-natural&modo=humedad&hv=1015&paso=humedo&pb=14.73&agua2=base";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::by_labels;

    fn get(b: &[Block], u: &str) -> String {
        b.iter()
            .flat_map(|b| &b.rows)
            .find(|r| r.unit == u)
            .unwrap_or_else(|| panic!("{u}"))
            .rounded
            .clone()
    }

    fn run(q: &str, lang: Lang) -> Vec<Block> {
        let (f, p) = SPEC.parse_query(q);
        assert!(p.is_empty(), "{p:?}");
        compute(&f, lang).unwrap()
    }

    /// B.1 y B.2 con las sumas de la tabla, siguiendo los rótulos de la pantalla.
    #[test]
    fn example_by_labels() {
        let mut f = by_labels(
            &SPEC,
            "gas",
            &[("Componentes", "Mezcla 100 1180,83 0,69980 0,01480")],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(b.len(), 2);
        assert!(b[0].notes.is_empty());
        assert_eq!(b[0].title, "A 14,696 psia y 60 °F");
        assert_eq!(get(&b, "Poder calorífico bruto, Hv/Z (Btu/ft³)"), "1184,6");
        assert_eq!(get(&b, "Densidad relativa real (G)"), "0,7018");
        assert_eq!(get(&b, "Compresibilidad (Z)"), "0,9968");
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 7);
        f.set("pb", "14,65".into());
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Poder calorífico bruto, Hv/Z (Btu/ft³)"), "1180,9");
    }

    /// B.3, B.6 y B.9, con los líquidos.
    #[test]
    fn water_in_the_gas() {
        let b = run(B3, Lang::Es);
        assert_eq!(get(&b, "Poder calorífico bruto, Hv/Z (Btu/ft³)"), "1164,4");
        assert_eq!(get(&b, "Densidad relativa real (G)"), "0,7007");
        assert_eq!(get(&b, "Compresibilidad (Z)"), "0,9964");
        assert_eq!(get(&b, "Total"), "18,401");
        assert_eq!(get(&b, "C1"), "13,843");
        assert_eq!(get(&b, "Agua"), "0,100");
        let b = run(B6, Lang::En);
        assert_eq!(get(&b, "Water it carries (lb/MMft³)"), "768.3");
        assert_eq!(get(&b, "Water (mol %)"), "1.623");
        assert_eq!(get(&b, "Gross heating value, Hv/Z (Btu/ft³)"), "1162.2");
        assert_eq!(get(&b, "Total"), "18.358");
        let (f, _) = SPEC.parse_query(B6);
        assert_eq!(steps(&f, Lang::En).unwrap().len(), 11);
        let b = run(B9, Lang::Pt);
        assert_eq!(get(&b, "Poder calorífico bruto, Hv/Z (MJ/m³)"), "43,498");
        assert_eq!(get(&b, "Total"), "2,461");
        // Medida: 768 lb/MMft³ (B.7), o la misma en % mol.
        let base = B3.replace("agua=base", "agua=lb&lb=768");
        assert_eq!(
            get(
                &run(&base, Lang::Es),
                "Poder calorífico bruto, Hv/Z (Btu/ft³)"
            ),
            "1165,9"
        );
        let base = B3.replace("agua=base", "agua=mol&mol=1,618");
        assert_eq!(
            get(
                &run(&base, Lang::Es),
                "Poder calorífico bruto, Hv/Z (Btu/ft³)"
            ),
            "1165,9"
        );
    }

    #[test]
    fn hexanes_plus() {
        let b = run(B10, Lang::Es);
        assert_eq!(get(&b, "Poder calorífico ideal, Hv (Btu/ft³)"), "5129,2");
        assert_eq!(get(&b, "Factor de suma (b)"), "0,0864");
        assert_eq!(get(&b, "Relación gas/líquido (ft³/gal)"), "22,975");
        let (f, _) = SPEC.parse_query(B10);
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 4);
        // Sin la relación en algún renglón no sale la del conjunto.
        let b = run(&B10.replace("%2019.57", ""), Lang::Es);
        assert_eq!(b[0].rows.len(), 4);
    }

    /// Anexo C: los cuatro ejemplos.
    #[test]
    fn dry_and_wet() {
        let hv = |q: &str, u: &str| get(&run(q, Lang::Es), u);
        assert_eq!(hv(C1, "Seco (Btu/ft³)"), "1033,0");
        let q = "?pantalla=gas-natural&modo=humedad&hv=1033&paso=seco&pb=14.73";
        assert_eq!(hv(q, "Húmedo (Btu/ft³)"), "1015,0");
        let q = "?pantalla=gas-natural&modo=humedad&hv=1050&pb=14.73&agua2=lb&lb2=30";
        assert_eq!(hv(q, "Húmedo (Btu/ft³)"), "1049,3");
        let q = "?pantalla=gas-natural&modo=humedad&hv=1075&paso=humedo&pb=15.025&agua2=lb&lb2=35";
        assert_eq!(hv(q, "Seco (Btu/ft³)"), "1075,8");
        let (f, _) = SPEC.parse_query(q);
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 3);
    }

    #[test]
    fn warnings_and_problems() {
        // Composición que no suma 100 %.
        let b = run(
            "?pantalla=gas-natural&comp=C1%2095%201010%200.5539%200.0116",
            Lang::Es,
        );
        assert_eq!(b[0].notes.len(), 1);
        for q in [
            "?pantalla=gas-natural&comp=C1%2095%201010",
            "?pantalla=gas-natural&u=si&agua=lb&lb=30&comp=C1%20100%2037.7%200.55%200.004",
            "?pantalla=gas-natural&agua=mol&mol=100&comp=C1%20100%201010%200.55%200.0116",
            "?pantalla=gas-natural&agua=flujo&tf=500&pf=28&comp=C1%20100%201010%200.55%200.0116",
        ] {
            let (f, p) = SPEC.parse_query(q);
            assert!(p.is_empty(), "{q}");
            assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))), "{q}");
        }
        // Un enlace con letras entre los números no se calcula a medias.
        let (_, p) = SPEC.parse_query("?pantalla=gas-natural&comp=C1%2095%20x%201010");
        assert_eq!(p, ["comp"]);
        assert_eq!(
            compute(&SPEC.form(), Lang::Es),
            Err(Problem::Missing("comp"))
        );
    }
}
