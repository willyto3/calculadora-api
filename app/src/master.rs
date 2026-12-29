//! Pantalla Medidor maestro (API MPMS 12.2.5): volumen base de un probador de campo con un medidor
//! que se prueba antes y después contra un probador maestro. Tres pasos en tres modos: factor del
//! medidor maestro, corridas del probador de campo y volumen base con tres o más juegos. En bbl,
//! °F y psig.

use crate::conv::Row;
use crate::form::{FormError, Screen};
use crate::i18n::{Lang, error_text, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, lines, localize_cite, need, need_pos,
    pick, plain, row, step, with_cite,
};
use crate::steps::Step;
use api_core::Group;
use api_core::calculator::{BaseKind, rho60_from_base};
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms12_2_5 as c;
use api_core::norm::Norm;

const MMF: &[&str] = &["mmf"];
const FIELD: &[&str] = &["corridas"];
const BPV: &[&str] = &["bpv"];
const RUNS: &[&str] = &["mmf", "corridas"];
const PIPE: &[&str] = &["interno", "externo"];

static FIELDS: [Field; 27] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            (
                "mmf",
                [
                    "1. Factor del medidor maestro",
                    "1. Master meter factor",
                    "1. Fator do medidor mestre",
                ],
            ),
            (
                "corridas",
                [
                    "2. Corridas del probador",
                    "2. Prover runs",
                    "2. Corridas do provador",
                ],
            ),
            (
                "bpv",
                ["3. Volumen base (BPV)", "3. Base volume (BPV)", "3. Volume base (BPV)"],
            ),
        ],
        &[],
    ),
    Field::choice(
        "liq",
        ["Líquido", "Liquid", "Líquido"],
        &[
            ("crudo", ["Crudo", "Crude oil", "Petróleo cru"]),
            ("producto", ["Producto", "Product", "Produto"]),
            ("agua", ["Agua", "Water", "Água"]),
        ],
        RUNS,
    )
    .narrow(),
    Field::num(
        "api",
        ["°API a 60 °F", "°API at 60 °F", "°API a 60 °F"],
        RUNS,
    )
    .when("liq", &["crudo", "producto"]),
    Field::num(
        "nkf",
        [
            "Factor K nominal del maestro (pulsos/bbl)",
            "Master meter nominal K-factor (pulses/bbl)",
            "Fator K nominal do mestre (pulsos/bbl)",
        ],
        RUNS,
    )
    .wide(),
    // El probador maestro.
    Field::choice(
        "pat",
        ["Probador maestro", "Master prover", "Provador mestre"],
        &[
            (
                "interno",
                [
                    "De desplazamiento",
                    "Displacement",
                    "De deslocamento",
                ],
            ),
            (
                "externo",
                [
                    "Volumen pequeño, detectores externos",
                    "Small volume, external detectors",
                    "Pequeno volume, detectores externos",
                ],
            ),
            ("tanque", ["Tanque abierto", "Open tank", "Tanque aberto"]),
        ],
        MMF,
    ),
    Field::num(
        "bpvm",
        [
            "Volumen base, BPVmp (bbl)",
            "Base volume, BPVmp (bbl)",
            "Volume base, BPVmp (bbl)",
        ],
        MMF,
    )
    .when("pat", PIPE),
    Field::num(
        "gc",
        [
            "Coef. cúbico, Gc (×10⁻⁶ /°F)",
            "Cubical coeff., Gc (×10⁻⁶ /°F)",
            "Coef. cúbico, Gc (×10⁻⁶ /°F)",
        ],
        MMF,
    )
    .when("pat", &["interno", "tanque"]),
    Field::num(
        "ga",
        [
            "Coef. de área, Ga (×10⁻⁶ /°F)",
            "Area coeff., Ga (×10⁻⁶ /°F)",
            "Coef. de área, Ga (×10⁻⁶ /°F)",
        ],
        MMF,
    )
    .when("pat", &["externo"]),
    Field::num(
        "gl",
        [
            "Coef. lineal de la varilla, Gl (×10⁻⁶ /°F)",
            "Linear coeff. of the shaft, Gl (×10⁻⁶ /°F)",
            "Coef. linear da haste, Gl (×10⁻⁶ /°F)",
        ],
        MMF,
    )
    .when("pat", &["externo"]),
    Field::num(
        "id",
        [
            "Diámetro interior, ID (in)",
            "Inside diameter, ID (in)",
            "Diâmetro interno, ID (in)",
        ],
        MMF,
    )
    .when("pat", PIPE),
    Field::num(
        "wt",
        ["Espesor, WT (in)", "Wall thickness, WT (in)", "Espessura, WT (in)"],
        MMF,
    )
    .when("pat", PIPE),
    Field::num(
        "e",
        [
            "Módulo de elasticidad, E (psi)",
            "Modulus of elasticity, E (psi)",
            "Módulo de elasticidade, E (psi)",
        ],
        MMF,
    )
    .when("pat", PIPE),
    Field::area(
        "rin",
        [
            "Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón",
            "Runs: Tmp, Pmp, pulses, Tmm and Pmm per line",
            "Corridas: Tmp, Pmp, pulsos, Tmm e Pmm por linha",
        ],
        MMF,
    )
    .when("pat", &["interno"]),
    Field::area(
        "rex",
        [
            "Corridas: Tmp, Pmp, Td, pulsos, Tmm y Pmm por renglón",
            "Runs: Tmp, Pmp, Td, pulses, Tmm and Pmm per line",
            "Corridas: Tmp, Pmp, Td, pulsos, Tmm e Pmm por linha",
        ],
        MMF,
    )
    .when("pat", &["externo"]),
    Field::area(
        "rta",
        [
            "Corridas: volumen (bbl), Tmp, pulsos, Tmm y Pmm por renglón",
            "Runs: volume (bbl), Tmp, pulses, Tmm and Pmm per line",
            "Corridas: volume (bbl), Tmp, pulsos, Tmm e Pmm por linha",
        ],
        MMF,
    )
    .when("pat", &["tanque"]),
    Field::choice(
        "met",
        ["Método", "Method", "Método"],
        &[
            (
                "factores",
                [
                    "Promedio de los factores de cada corrida",
                    "Average of the factors of each run",
                    "Média dos fatores de cada corrida",
                ],
            ),
            (
                "datos",
                [
                    "Promedio de los datos de las corridas",
                    "Average of the data of the runs",
                    "Média dos dados das corridas",
                ],
            ),
        ],
        MMF,
    )
    .hint([
        "Temperatura (°F) y presión (psig) en el probador maestro (mp) y en el medidor maestro (mm); Td es la de la varilla de los detectores. En un tanque, el volumen es la lectura de arriba menos la de abajo. Escribe solo las corridas seguidas que se aceptan, de 5 a 10.",
        "Temperature (°F) and pressure (psig) in the master prover (mp) and the master meter (mm); Td is that of the detector shaft. In a tank, the volume is the upper reading minus the lower one. Type only the accepted consecutive runs, 5 to 10.",
        "Temperatura (°F) e pressão (psig) no provador mestre (mp) e no medidor mestre (mm); Td é a da haste dos detectores. Em um tanque, o volume é a leitura de cima menos a de baixo. Digite só as corridas seguidas aceitas, de 5 a 10.",
    ]),
    // El probador de campo.
    Field::num(
        "mi",
        ["MMF inicial", "Starting MMF", "MMF inicial"],
        FIELD,
    ),
    Field::num("mf", ["MMF final", "Final MMF", "MMF final"], FIELD),
    Field::choice(
        "tipo",
        ["Probador de campo", "Field prover", "Provador de campo"],
        &[
            ("uni", ["Unidireccional", "Unidirectional", "Unidirecional"]),
            ("bi", ["Bidireccional", "Bidirectional", "Bidirecional"]),
        ],
        FIELD,
    )
    .narrow(),
    Field::choice(
        "pared",
        ["Pared", "Wall", "Parede"],
        &[
            ("simple", ["Simple", "Single", "Simples"]),
            ("doble", ["Doble (CPSp = 1)", "Double (CPSp = 1)", "Dupla (CPSp = 1)"]),
        ],
        FIELD,
    )
    .narrow(),
    Field::num(
        "gcp",
        [
            "Coef. cúbico, Gc (×10⁻⁶ /°F)",
            "Cubical coeff., Gc (×10⁻⁶ /°F)",
            "Coef. cúbico, Gc (×10⁻⁶ /°F)",
        ],
        FIELD,
    )
    .wide(),
    Field::num(
        "idp",
        [
            "Diámetro interior, ID (in)",
            "Inside diameter, ID (in)",
            "Diâmetro interno, ID (in)",
        ],
        FIELD,
    )
    .when("pared", &["simple"]),
    Field::num(
        "wtp",
        ["Espesor, WT (in)", "Wall thickness, WT (in)", "Espessura, WT (in)"],
        FIELD,
    )
    .when("pared", &["simple"]),
    Field::num(
        "ep",
        [
            "Módulo de elasticidad, E (psi)",
            "Modulus of elasticity, E (psi)",
            "Módulo de elasticidade, E (psi)",
        ],
        FIELD,
    )
    .when("pared", &["simple"])
    .wide(),
    Field::area(
        "runi",
        [
            "Corridas: pulsos, Tmm, Pmm, Tp y Pp por renglón",
            "Runs: pulses, Tmm, Pmm, Tp and Pp per line",
            "Corridas: pulsos, Tmm, Pmm, Tp e Pp por linha",
        ],
        FIELD,
    )
    .when("tipo", &["uni"])
    .hint([
        "Temperatura (°F) y presión (psig) en el medidor maestro (mm) y en el probador (p). Las corridas seguidas que se aceptan, de 3 a 6.",
        "Temperature (°F) and pressure (psig) in the master meter (mm) and the prover (p). The accepted consecutive runs, 3 to 6.",
        "Temperatura (°F) e pressão (psig) no medidor mestre (mm) e no provador (p). As corridas seguidas aceitas, de 3 a 6.",
    ]),
    Field::area(
        "rbi",
        [
            "Pasadas: pulsos, Tmm, Pmm, Tp y Pp por renglón",
            "Passes: pulses, Tmm, Pmm, Tp and Pp per line",
            "Passagens: pulsos, Tmm, Pmm, Tp e Pp por linha",
        ],
        FIELD,
    )
    .when("tipo", &["bi"])
    .hint([
        "Una ida y su vuelta en renglones seguidos. Temperatura (°F) y presión (psig) en el medidor maestro (mm) y en el probador (p). De 3 a 6 viajes redondos seguidos.",
        "An out pass and its back pass on consecutive lines. Temperature (°F) and pressure (psig) in the master meter (mm) and the prover (p). From 3 to 6 consecutive round trips.",
        "Uma ida e a sua volta em linhas seguidas. Temperatura (°F) e pressão (psig) no medidor mestre (mm) e no provador (p). De 3 a 6 viagens redondas seguidas.",
    ]),
    Field::area(
        "juegos",
        [
            "Juegos: volumen (bbl) y caudal por renglón",
            "Sets: volume (bbl) and flow rate per line",
            "Conjuntos: volume (bbl) e vazão por linha",
        ],
        BPV,
    )
    .hint([
        "El volumen promedio de cada juego de corridas (paso 2), con su caudal en cualquier unidad. Hacen falta tres o más, y cada uno a un caudal al menos 25 % distinto del anterior. Sin el caudal, eso no se revisa.",
        "The average volume of each set of runs (step 2), with its flow rate in any unit. Three or more are needed, each at a flow rate at least 25 % different from the previous one. Without the flow rate, that is not checked.",
        "O volume médio de cada conjunto de corridas (passo 2), com a sua vazão em qualquer unidade. São precisos três ou mais, cada um a uma vazão pelo menos 25 % diferente da anterior. Sem a vazão, isso não é conferido.",
    ]),
];

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

fn range(lang: Lang, e: api_core::OutOfRange) -> Problem {
    Problem::Bad(error_text(lang, &FormError::Range(e)))
}

fn liquid(f: &ModForm, lang: Lang) -> Result<c::Liquid, Problem> {
    let group = match f.get("liq") {
        "agua" => return Ok(c::Liquid::Water),
        "producto" => Group::Product,
        _ => Group::Crude,
    };
    let rho =
        rho60_from_base(BaseKind::Api60, need(f, "api")?, group).map_err(|e| range(lang, e))?;
    Ok(c::Liquid::Hydrocarbon {
        group,
        rho60: rho.rho60,
    })
}

/// Los renglones de un área, todos con `count` números.
fn table(
    f: &ModForm,
    key: &'static str,
    count: usize,
    lang: Lang,
) -> Result<Vec<Vec<f64>>, Problem> {
    let l = lines(f.get(key))?;
    if l.is_empty() {
        return Err(Problem::Missing(key));
    }
    match l.iter().position(|x| x.len() != count) {
        None => Ok(l),
        Some(i) => Err(Problem::Bad(match lang {
            Lang::Es => format!(
                "El renglón {} trae {} números y van {count}.",
                i + 1,
                l[i].len()
            ),
            Lang::En => format!(
                "Line {} has {} numbers and takes {count}.",
                i + 1,
                l[i].len()
            ),
            Lang::Pt => format!(
                "A linha {} traz {} números e vão {count}.",
                i + 1,
                l[i].len()
            ),
        })),
    }
}

fn wall(
    f: &ModForm,
    id: &'static str,
    wt: &'static str,
    e: &'static str,
) -> Result<c::Wall, Problem> {
    Ok(c::Wall::Single {
        id: need_pos(f, id)?,
        wt: need_pos(f, wt)?,
        e: need_pos(f, e)?,
    })
}

struct Proving {
    liquid: c::Liquid,
    steel: c::Steel,
    nkf: f64,
    runs: Vec<c::MasterRun>,
    /// Método de datos promedio.
    data: bool,
}

fn proving(f: &ModForm, lang: Lang) -> Result<Proving, Problem> {
    let liquid = liquid(f, lang)?;
    let nkf = need_pos(f, "nkf")?;
    let state = |t: f64, p: f64| c::State { t, p };
    let (steel, runs) = match f.get("pat") {
        "tanque" => (
            c::Steel {
                expansion: c::Expansion::Cubical(need(f, "gc")? * 1e-6),
                wall: c::Wall::Balanced,
            },
            table(f, "rta", 5, lang)?
                .iter()
                .map(|l| c::MasterRun {
                    bpv: l[0],
                    prover: state(l[1], 0.0),
                    td: None,
                    pulses: l[2],
                    meter: state(l[3], l[4]),
                })
                .collect(),
        ),
        "externo" => {
            let bpv = need_pos(f, "bpvm")?;
            (
                c::Steel {
                    expansion: c::Expansion::External {
                        area: need(f, "ga")? * 1e-6,
                        linear: need(f, "gl")? * 1e-6,
                    },
                    wall: wall(f, "id", "wt", "e")?,
                },
                table(f, "rex", 6, lang)?
                    .iter()
                    .map(|l| c::MasterRun {
                        bpv,
                        prover: state(l[0], l[1]),
                        td: Some(l[2]),
                        pulses: l[3],
                        meter: state(l[4], l[5]),
                    })
                    .collect(),
            )
        }
        _ => {
            let bpv = need_pos(f, "bpvm")?;
            (
                c::Steel {
                    expansion: c::Expansion::Cubical(need(f, "gc")? * 1e-6),
                    wall: wall(f, "id", "wt", "e")?,
                },
                table(f, "rin", 5, lang)?
                    .iter()
                    .map(|l| c::MasterRun {
                        bpv,
                        prover: state(l[0], l[1]),
                        td: None,
                        pulses: l[2],
                        meter: state(l[3], l[4]),
                    })
                    .collect(),
            )
        }
    };
    Ok(Proving {
        liquid,
        steel,
        nkf,
        runs,
        data: f.get("met") == "datos",
    })
}

/// Las corridas con las que se calcula, el resultado de cada una, el MMF y el rango. Con el método
/// de datos promedio es una sola, la promediada, y el rango es el de los pulsos (§9.5.2).
struct Proved {
    runs: Vec<(c::MasterRun, c::MasterResult)>,
    mmf: f64,
    mmf_raw: f64,
    range: Option<f64>,
}

fn prove(x: &Proving, lang: Lang) -> Result<Proved, Problem> {
    let used = if x.data {
        c::average_run(&x.runs).into_iter().collect()
    } else {
        x.runs.clone()
    };
    let runs = used
        .into_iter()
        .map(|q| {
            c::master_run(x.liquid, &x.steel, x.nkf, &q)
                .map(|y| (q, y))
                .map_err(|e| range(lang, e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let factors: Vec<f64> = runs.iter().map(|(_, y)| y.mmf).collect();
    let spread: Vec<f64> = if x.data {
        x.runs.iter().map(|q| q.pulses).collect()
    } else {
        factors.clone()
    };
    let mmf = c::mean_factor(&factors).ok_or(Problem::Missing("rin"))?;
    let mmf_raw = if x.data {
        runs[0].1.mmf_raw
    } else {
        factors.iter().sum::<f64>() / factors.len() as f64
    };
    Ok(Proved {
        runs,
        mmf,
        mmf_raw,
        range: c::range_percent(&spread),
    })
}

struct Campaign {
    liquid: c::Liquid,
    nkf: f64,
    mmf: f64,
    mmf_raw: f64,
    drift: f64,
    bidirectional: bool,
    passes: Vec<(c::FieldPass, c::FieldResult)>,
    /// Volumen de cada corrida: la pasada, o ida más vuelta.
    volumes: Vec<f64>,
}

fn campaign(f: &ModForm, lang: Lang) -> Result<Campaign, Problem> {
    let liquid = liquid(f, lang)?;
    let nkf = need_pos(f, "nkf")?;
    let (start, stop) = (need_pos(f, "mi")?, need_pos(f, "mf")?);
    let mmf = c::mean_factor(&[start, stop]).unwrap_or(start);
    let steel = c::Steel {
        expansion: c::Expansion::Cubical(need(f, "gcp")? * 1e-6),
        wall: if f.get("pared") == "doble" {
            c::Wall::Balanced
        } else {
            wall(f, "idp", "wtp", "ep")?
        },
    };
    let bidirectional = f.get("tipo") == "bi";
    let rows = table(f, if bidirectional { "rbi" } else { "runi" }, 5, lang)?;
    if bidirectional && rows.len() % 2 != 0 {
        return Err(Problem::Bad(with_cite(
            lang,
            Norm::Mpms12_2_5.at("§12.1.4"),
            pick(
                lang,
                &[
                    "Falta una pasada: cada ida lleva su vuelta en el renglón siguiente.",
                    "A pass is missing: each out pass takes its back pass on the next line.",
                    "Falta uma passagem: cada ida leva a sua volta na linha seguinte.",
                ],
            ),
        )));
    }
    let passes = rows
        .iter()
        .map(|l| {
            let q = c::FieldPass {
                pulses: l[0],
                meter: c::State { t: l[1], p: l[2] },
                prover: c::State { t: l[3], p: l[4] },
            };
            c::field_pass(liquid, &steel, nkf, mmf, &q)
                .map(|y| (q, y))
                .map_err(|e| range(lang, e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let volumes = if bidirectional {
        passes
            .chunks(2)
            .map(|p| c::round_volume(p[0].1.vb + p[1].1.vb))
            .collect()
    } else {
        passes.iter().map(|(_, y)| y.vb).collect()
    };
    Ok(Campaign {
        liquid,
        nkf,
        mmf,
        mmf_raw: (start + stop) / 2.0,
        drift: c::drift_percent(start, stop),
        bidirectional,
        passes,
        volumes,
    })
}

/// Un volumen en bbl con los decimales de la Tabla 9.
fn bbl(lang: Lang, label: &str, x: f64, raw: f64) -> Row {
    let d = c::volume_decimals(x);
    row(lang, label, x, d, raw, d + 2)
}

const RANGE: T3 = ["Rango (%)", "Range (%)", "Faixa (%)"];
const INSIDE: T3 = ["Dentro de 0,020 %", "Within 0.020 %", "Dentro de 0,020 %"];

/// Renglones del rango y del veredicto, con la cantidad de corridas que pide la norma.
fn verdict(lang: Lang, range: Option<f64>, count: usize, (min, max): (usize, usize)) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(x) = range {
        rows.push(row(lang, pick(lang, &RANGE), r(x, 0.001), 3, x, 5));
    }
    let text = if count < min {
        match lang {
            Lang::Es => format!("No: hacen falta {min} seguidas"),
            Lang::En => format!("No: {min} in a row are needed"),
            Lang::Pt => format!("Não: são precisas {min} seguidas"),
        }
    } else if count > max {
        match lang {
            Lang::Es => format!("No: son {max} como máximo"),
            Lang::En => format!("No: {max} at most"),
            Lang::Pt => format!("Não: são {max} no máximo"),
        }
    } else if range.is_some_and(c::within) {
        pick(lang, &["Sí", "Yes", "Sim"]).to_string()
    } else {
        "No".replace("No", pick(lang, &["No", "No", "Não"]))
    };
    rows.push(plain(pick(lang, &INSIDE), text));
    rows
}

const MMF_NAME: T3 = [
    "Factor del medidor maestro (MMF)",
    "Master meter factor (MMF)",
    "Fator do medidor mestre (MMF)",
];
const RUN: T3 = ["Corrida", "Run", "Corrida"];
const AVERAGE: T3 = ["Corrida promediada", "Averaged run", "Corrida média"];
const CPV: T3 = [
    "Volumen promedio (CPV)",
    "Average volume (CPV)",
    "Volume médio (CPV)",
];
const MMF_AVG: T3 = ["MMF promedio", "Average MMF", "MMF médio"];
const DRIFT: T3 = [
    "Diferencia entre MMF (%)",
    "Difference between MMFs (%)",
    "Diferença entre MMF (%)",
];

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    match f.get("modo") {
        "corridas" => compute_field(f, lang),
        "bpv" => compute_bpv(f, lang),
        _ => compute_mmf(f, lang),
    }
}

fn compute_mmf(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let x = proving(f, lang)?;
    let y = prove(&x, lang)?;
    let mut rows = vec![row(lang, p(MMF_NAME), y.mmf, 6, y.mmf_raw, 8)];
    rows.extend(verdict(lang, y.range, x.runs.len(), c::MMF_RUNS));
    let mut out = vec![block(
        lang,
        &["Medidor maestro", "Master meter", "Medidor mestre"],
        rows,
    )];
    if x.data {
        let (_, z) = &y.runs[0];
        out.push(block(
            lang,
            &[
                "Con los datos promedio",
                "With the average data",
                "Com os dados médios",
            ],
            vec![
                bbl(lang, "GSVmp (bbl)", z.gsv, z.gsv),
                bbl(lang, "ISVmm (bbl)", z.isv, z.isv),
            ],
        ));
    } else {
        out.push(block(
            lang,
            &[
                "Factor de cada corrida (IMMF)",
                "Factor of each run (IMMF)",
                "Fator de cada corrida (IMMF)",
            ],
            y.runs
                .iter()
                .enumerate()
                .map(|(i, (_, z))| {
                    row(
                        lang,
                        &format!("{} {}", p(RUN), i + 1),
                        z.mmf,
                        6,
                        z.mmf_raw,
                        8,
                    )
                })
                .collect(),
        ));
    }
    Ok(out)
}

fn compute_field(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let x = campaign(f, lang)?;
    let n = x.volumes.len();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let avg = c::mean_volume(&x.volumes).ok_or(Problem::Missing("runi"))?;
    let mut rows = vec![bbl(
        lang,
        &format!("{} (bbl)", p(CPV)),
        avg,
        mean(&x.volumes),
    )];
    rows.extend(verdict(
        lang,
        c::range_percent(&x.volumes),
        n,
        c::FIELD_RUNS,
    ));
    rows.push(row(lang, p(MMF_AVG), x.mmf, 6, x.mmf_raw, 8));
    rows.push(row(lang, p(DRIFT), r(x.drift, 0.001), 3, x.drift, 5));
    let first = block(
        lang,
        &[
            "Volumen a 60 °F y 0 psig",
            "Volume at 60 °F and 0 psig",
            "Volume a 60 °F e 0 psig",
        ],
        rows,
    )
    .with_note_if(
        !c::within(x.drift),
        p([
            "El MMF inicial y el final difieren en más de 0,020 %: el juego de corridas se repite (§12.1.4).",
            "The starting and final MMF differ by more than 0.020 %: the set of runs is repeated (§12.1.4).",
            "O MMF inicial e o final diferem em mais de 0,020 %: o conjunto de corridas se repete (§12.1.4).",
        ]),
    );
    let mut each = Vec::new();
    if x.bidirectional {
        let side = |k: usize| -> Vec<f64> {
            x.passes
                .iter()
                .skip(k)
                .step_by(2)
                .map(|(_, y)| y.vb)
                .collect()
        };
        for (t, v) in [
            (["Ida, promedio", "Out, average", "Ida, média"], side(0)),
            (
                ["Vuelta, promedio", "Back, average", "Volta, média"],
                side(1),
            ),
        ] {
            each.push(bbl(lang, p(t), c::mean_volume(&v).unwrap_or(0.0), mean(&v)));
        }
    }
    for (i, v) in x.volumes.iter().enumerate() {
        let (t, raw) = if x.bidirectional {
            (["Viaje", "Round trip", "Viagem"], *v)
        } else {
            (RUN, x.passes[i].1.vb_raw)
        };
        each.push(bbl(lang, &format!("{} {}", p(t), i + 1), *v, raw));
    }
    Ok(vec![
        first,
        block(
            lang,
            &[
                "Volumen de cada corrida (bbl)",
                "Volume of each run (bbl)",
                "Volume de cada corrida (bbl)",
            ],
            each,
        ),
    ])
}

/// Volumen y caudal (si se escribió) de cada juego.
fn sets(f: &ModForm, lang: Lang) -> Result<Vec<(f64, Option<f64>)>, Problem> {
    let l = lines(f.get("juegos"))?;
    if l.is_empty() {
        return Err(Problem::Missing("juegos"));
    }
    if l.iter().any(|x| x.len() > 2) || l.iter().any(|x| x.len() != l[0].len()) {
        return Err(bad(
            lang,
            [
                "Cada juego lleva su volumen y, si se quiere revisar, su caudal: los mismos datos en todos los renglones.",
                "Each set takes its volume and, to check it, its flow rate: the same data on every line.",
                "Cada conjunto leva o seu volume e, para conferir, a sua vazão: os mesmos dados em todas as linhas.",
            ],
        ));
    }
    if l.iter().flatten().any(|x| *x <= 0.0) {
        return Err(Problem::NotPositive("juegos"));
    }
    Ok(l.iter().map(|x| (x[0], x.get(1).copied())).collect())
}

/// El menor cambio de caudal entre juegos seguidos, en % del anterior.
fn flow_change(x: &[(f64, Option<f64>)]) -> Option<f64> {
    x.windows(2)
        .map(|w| Some(((w[1].1? - w[0].1?) / w[0].1? * 100.0).abs()))
        .collect::<Option<Vec<f64>>>()?
        .into_iter()
        .reduce(f64::min)
}

fn compute_bpv(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let x = sets(f, lang)?;
    let v: Vec<f64> = x.iter().map(|s| s.0).collect();
    let raw = v.iter().sum::<f64>() / v.len() as f64;
    let b = c::mean_volume(&v).ok_or(Problem::Missing("juegos"))?;
    let mut rows = vec![
        bbl(lang, "BPV (bbl)", b, raw),
        row(lang, "BPV (gal)", r(b * 42.0, 0.001), 3, b * 42.0, 5),
        row(lang, "BPV (in³)", r(b * 9702.0, 1.0), 0, b * 9702.0, 2),
    ];
    rows.extend(verdict(
        lang,
        c::range_percent(&v),
        v.len(),
        (c::SETS, usize::MAX),
    ));
    let change = flow_change(&x);
    if let Some(q) = change {
        rows.push(row(
            lang,
            p([
                "Menor cambio de caudal (%)",
                "Smallest flow rate change (%)",
                "Menor mudança de vazão (%)",
            ]),
            r(q, 0.1),
            1,
            q,
            3,
        ));
    }
    Ok(vec![
        block(
            lang,
            &[
                "Volumen base a 60 °F y 0 psig",
                "Base volume at 60 °F and 0 psig",
                "Volume base a 60 °F e 0 psig",
            ],
            rows,
        )
        .with_note_if(
            change.is_some_and(|q| q < c::FLOW_CHANGE),
            p([
                "El caudal debe cambiar 25 % o más entre un juego y el siguiente (§9.1 y §9.2).",
                "The flow rate must change by 25 % or more between one set and the next (§9.1 and §9.2).",
                "A vazão deve mudar 25 % ou mais entre um conjunto e o seguinte (§9.1 e §9.2).",
            ]),
        ),
    ])
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    match f.get("modo") {
        "corridas" => steps_field(f, lang),
        "bpv" => steps_bpv(f, lang),
        _ => steps_mmf(f, lang),
    }
}

/// Los factores de un líquido, con el nombre que les toca (con agua, CTDW en el medidor).
fn meter_data(lang: Lang, x: &c::MeterFactors, water: bool) -> String {
    format!(
        "{} = {}; CPLmm = {}",
        if water { "CTDW" } else { "CTLmm" },
        fx(lang, x.ctl, 6),
        fx(lang, x.cpl, 6)
    )
}

fn prover_data(lang: Lang, x: &c::ProverFactors) -> String {
    format!(
        "CTS = {}; CPS = {}; CTL = {}; CPL = {}",
        fx(lang, x.cts, 6),
        fx(lang, x.cps, 6),
        fx(lang, x.ctl, 6),
        fx(lang, x.cpl, 6)
    )
}

fn vol(lang: Lang, x: f64) -> String {
    format!("{} bbl", fx(lang, x, c::volume_decimals(x)))
}

const CCF_P: T3 = [
    "factor combinado del probador",
    "combined factor of the prover",
    "fator combinado do provador",
];
const CCF_M: T3 = [
    "factor combinado del medidor",
    "combined factor of the meter",
    "fator combinado do medidor",
];

fn steps_mmf(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let x = proving(f, lang).ok()?;
    let y = prove(&x, lang).ok()?;
    let water = x.liquid == c::Liquid::Water;
    let s = |s: &str| localize_cite(lang, &format!("MPMS 12.2.5 {s}"));
    let sec = if x.data { "§12.1.2" } else { "§12.1.1" };
    let t = |t: f64| format!("{} °F", fx(lang, t, 1));
    let psi = |v: f64| format!("{} psig", fx(lang, v, 0));
    let mut out = Vec::new();
    for (i, (q, z)) in y.runs.iter().enumerate() {
        let name = if x.data {
            p(AVERAGE).to_string()
        } else {
            format!("{} {}", p(RUN), i + 1)
        };
        out.push(step(
            &format!("{name}, {} (CCFmp)", p(CCF_P)),
            &s(sec),
            format!(
                "Tmp = {}; Pmp = {}; {}",
                t(q.prover.t),
                psi(q.prover.p),
                prover_data(lang, &z.prover)
            ),
            z.prover.ccf,
            6,
            "",
        ));
        out.push(step(
            &format!("{name}, {} (CCFmm)", p(CCF_M)),
            &s(sec),
            format!(
                "Tmm = {}; Pmm = {}; {}",
                t(q.meter.t),
                psi(q.meter.p),
                meter_data(lang, &z.meter, water)
            ),
            z.meter.ccf,
            6,
            "",
        ));
        out.push(step(
            &format!("{name}, GSVmp"),
            &s(sec),
            format!("BPVmp = {}; CCFmp", vol(lang, q.bpv)),
            q.bpv * z.prover.ccf,
            7,
            "bbl",
        ));
        out.push(step(
            &format!("{name}, ISVmm"),
            &s(sec),
            format!(
                "{} {}; {} {}/bbl; CCFmm",
                n(lang, format!("{}", r(q.pulses, 1e-4))),
                p(["pulsos", "pulses", "pulsos"]),
                n(lang, x.nkf.to_string()),
                p(["pulsos", "pulses", "pulsos"]),
            ),
            z.iv * z.meter.ccf,
            7,
            "bbl",
        ));
        out.push(step(
            &format!("{name}, {}", if x.data { "MMF" } else { "IMMF" }),
            &s(sec),
            format!("GSVmp = {}; ISVmm = {}", vol(lang, z.gsv), vol(lang, z.isv)),
            z.mmf_raw,
            8,
            "",
        ));
    }
    if let Some(v) = y.range {
        out.push(step(
            p(if x.data {
                [
                    "Rango de los pulsos",
                    "Range of the pulses",
                    "Faixa dos pulsos",
                ]
            } else {
                ["Rango de los IMMF", "Range of the IMMFs", "Faixa dos IMMF"]
            }),
            &s("§9.4"),
            count(lang, x.runs.len()),
            v,
            5,
            "%",
        ));
    }
    if !x.data {
        out.push(step(
            p([
                "MMF, promedio de los IMMF",
                "MMF, average of the IMMFs",
                "MMF, média dos IMMF",
            ]),
            &s(sec),
            count(lang, x.runs.len()),
            y.mmf_raw,
            8,
            "",
        ));
    }
    Some(out)
}

fn count(lang: Lang, k: usize) -> String {
    format!("{k} {}", pick(lang, &["corridas", "runs", "corridas"]))
}

fn steps_field(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let x = campaign(f, lang).ok()?;
    let water = x.liquid == c::Liquid::Water;
    let s = |s: &str| localize_cite(lang, &format!("MPMS 12.2.5 {s}"));
    let t = |t: f64| format!("{} °F", fx(lang, t, 1));
    let psi = |v: f64| format!("{} psig", fx(lang, v, 0));
    let mut out = vec![step(
        p(MMF_AVG),
        &s("§12.1.4"),
        format!(
            "{}; {}",
            n(lang, f.get("mi").trim()),
            n(lang, f.get("mf").trim())
        ),
        x.mmf_raw,
        8,
        "",
    )];
    for (i, (q, y)) in x.passes.iter().enumerate() {
        let name = if x.bidirectional {
            format!(
                "{} {}",
                if i % 2 == 0 {
                    p(["Ida", "Out", "Ida"])
                } else {
                    p(["Vuelta", "Back", "Volta"])
                },
                i / 2 + 1
            )
        } else {
            format!("{} {}", p(RUN), i + 1)
        };
        out.push(step(
            &format!("{name}, {} (CCFmm)", p(CCF_M)),
            &s("§12.1.3"),
            format!(
                "Tmm = {}; Pmm = {}; MMF = {}; {}",
                t(q.meter.t),
                psi(q.meter.p),
                fx(lang, x.mmf, 6),
                meter_data(lang, &y.meter, water)
            ),
            y.meter.ccf,
            6,
            "",
        ));
        out.push(step(
            &format!("{name}, ISVmm"),
            &s("§12.1.3"),
            format!(
                "{} {}; {} {}/bbl; CCFmm",
                n(lang, q.pulses.to_string()),
                p(["pulsos", "pulses", "pulsos"]),
                n(lang, x.nkf.to_string()),
                p(["pulsos", "pulses", "pulsos"]),
            ),
            y.iv * y.meter.ccf,
            6,
            "bbl",
        ));
        out.push(step(
            &format!("{name}, {} (CCFp)", p(CCF_P)),
            &s("§12.1.3"),
            format!(
                "Tp = {}; Pp = {}; {}",
                t(q.prover.t),
                psi(q.prover.p),
                prover_data(lang, &y.prover)
            ),
            y.prover.ccf,
            6,
            "",
        ));
        out.push(step(
            &format!(
                "{name}, {}",
                p(["volumen a la base", "volume at base", "volume na base"])
            ),
            &s("§12.1.4"),
            format!("ISVmm = {}; CCFp", vol(lang, y.isv)),
            y.vb_raw,
            6,
            "bbl",
        ));
    }
    if let Some(v) = c::range_percent(&x.volumes) {
        out.push(step(
            p([
                "Rango de las corridas",
                "Range of the runs",
                "Faixa das corridas",
            ]),
            &s("§9.4"),
            count(lang, x.volumes.len()),
            v,
            5,
            "%",
        ));
    }
    out.push(step(
        p(CPV),
        &s("§12.1.4"),
        count(lang, x.volumes.len()),
        x.volumes.iter().sum::<f64>() / x.volumes.len() as f64,
        6,
        "bbl",
    ));
    Some(out)
}

fn steps_bpv(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let x = sets(f, lang).ok()?;
    let v: Vec<f64> = x.iter().map(|s| s.0).collect();
    let s = |s: &str| localize_cite(lang, &format!("MPMS 12.2.5 {s}"));
    let list = v
        .iter()
        .map(|b| fx(lang, *b, c::volume_decimals(*b)))
        .collect::<Vec<_>>()
        .join("; ");
    let mut out = Vec::new();
    if let Some(k) = c::range_percent(&v) {
        out.push(step(
            p([
                "Rango de los juegos",
                "Range of the sets",
                "Faixa dos conjuntos",
            ]),
            &s("§9.4"),
            format!("{list} bbl"),
            k,
            5,
            "%",
        ));
    }
    out.push(step(
        p([
            "BPV: promedio de los juegos",
            "BPV: average of the sets",
            "BPV: média dos conjuntos",
        ]),
        &s("§12.1.4"),
        format!("{list} bbl"),
        v.iter().sum::<f64>() / v.len() as f64,
        6,
        "bbl",
    ));
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    let factors = match f.get("liq") {
        "agua" => "; CTDW: MPMS 11.4.1",
        _ => "; CTL, CPL: MPMS 11.1-2004",
    };
    match f.get("modo") {
        "bpv" => "API MPMS 12.2.5 (2001, R2016) §9 y §12.1.4".to_string(),
        "corridas" => format!("API MPMS 12.2.5 (2001, R2016) §12.1.3 y §12.1.4{factors}"),
        _ => format!("API MPMS 12.2.5 (2001, R2016) §12.1.1 y §12.1.2{factors}"),
    }
}

pub static SPEC: Spec = Spec {
    screen: Screen::Master,
    title: [
        "Probador con medidor maestro",
        "Prover by master meter",
        "Provador com medidor mestre",
    ],
    intro: [
        "Volumen base de un probador de campo con un medidor que se prueba antes y después contra un probador maestro. Los pasos 1 y 2 se repiten en cada juego, y el 3 los junta. En bbl, °F y psig.",
        "Base volume of a field prover with a meter that is proved before and after against a master prover. Steps 1 and 2 are repeated for each set, and step 3 brings them together. In bbl, °F and psig.",
        "Volume base de um provador de campo com um medidor que se prova antes e depois contra um provador mestre. Os passos 1 e 2 se repetem em cada conjunto, e o 3 os reúne. Em bbl, °F e psig.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "mmf"),
        ("liq", "crudo"),
        ("pat", "interno"),
        ("met", "factores"),
        ("tipo", "uni"),
        ("pared", "simple"),
    ],
    steps,
};

/// Ejemplo 1, juego I: MMF inicial con crudo de 40,7 °API; la norma imprime 1,000348.
#[cfg(test)]
pub const EX1_MMF: &str = "?pantalla=medidor-maestro&modo=mmf&liq=crudo&api=40.7&nkf=8400&pat=interno&bpvm=3.38126&gc=26.5&id=10.020&wt=0.365&e=28000000&rin=71.1%2094%2028402%2071.2%20100%0A71.1%2094%2028405%2071.2%20100%0A71.2%2094%2028404%2071.3%20100%0A71.3%2094%2028404%2071.3%20100%0A71.3%2094%2028403%2071.3%20100";
/// Ejemplo 1, juego I: tres corridas de un probador unidireccional; imprime 31,2582 bbl.
#[cfg(test)]
pub const EX1_RUNS: &str = "?pantalla=medidor-maestro&modo=corridas&liq=crudo&api=40.7&nkf=8400&mi=1.000348&mf=1.000197&gcp=18.6&wtp=0.375&ep=30000000&idp=19.25&runi=262612%2071.4%20100%2071.2%2088%0A262590%2071.6%20100%2071.4%2088%0A262604%2071.8%20100%2071.6%2088";
/// Ejemplo 2, juego I: gasolina de 57,2 °API y probador maestro de detectores externos; imprime
/// 1,000364.
#[cfg(test)]
pub const EX2_MMF: &str = "?pantalla=medidor-maestro&modo=mmf&liq=producto&api=57.2&nkf=2100&pat=externo&bpvm=0.357249&ga=12&gl=0.8&id=12.25&wt=0.875&e=28500000&rex=52%2095%2057%20749.965%2052.2%20100%0A52%2095%2057%20750.003%2052.2%20100%0A52%2095%2057%20749.986%2052.2%20100%0A52%2095%2057%20749.969%2052.2%20100%0A52%2095%2057%20750.01%2052.2%20100";
/// Ejemplo 2, juego I: tres viajes redondos de un bidireccional; imprime 125,0919 bbl.
#[cfg(test)]
pub const EX2_RUNS: &str = "?pantalla=medidor-maestro&modo=corridas&liq=producto&api=57.2&nkf=2100&mi=1.000364&mf=1.000297&tipo=bi&gcp=18.6&wtp=0.375&ep=30000000&idp=29.25&rbi=131283%2052.4%20100%2052.2%2090%0A131365%2052.6%20100%2052.4%2090%0A131278%2052.6%20100%2052.4%2090%0A131367%2052.6%20100%2052.4%2090%0A131286%2052.5%20100%2052.2%2090%0A131370%2052.6%20100%2052.4%2090";
/// Ejemplo 3, juego I: agua y un tanque como probador maestro; imprime 0,999975.
#[cfg(test)]
pub const EX3_MMF: &str = "?pantalla=medidor-maestro&modo=mmf&liq=agua&nkf=8400&pat=tanque&gc=18.6&rta=23.8095%2071.1%20200014%2071.2%2035%0A23.8095%2071.1%20200035%2071.2%2035%0A23.8095%2071.2%20200028%2071.3%2035%0A23.8095%2071.3%20200028%2071.3%2035%0A23.8095%2071.3%20200021%2071.3%2035";
/// Ejemplo 3, juego I: imprime 31,2479 bbl.
#[cfg(test)]
pub const EX3_RUNS: &str = "?pantalla=medidor-maestro&modo=corridas&liq=agua&nkf=8400&mi=0.999975&mf=0.999812&gcp=18.6&wtp=0.375&ep=30000000&idp=19.25&runi=262612%2071.4%20100%2071.2%2088%0A262590%2071.6%20100%2071.4%2088%0A262604%2071.8%20100%2071.6%2088";
/// Ejemplo 1: los tres juegos y su BPV, 31,2583 bbl.
#[cfg(test)]
pub const EX1_BPV: &str =
    "?pantalla=medidor-maestro&modo=bpv&juegos=31.2582%20600%0A31.2571%20400%0A31.2597%20800";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::by_labels;

    fn find<'a>(b: &'a [Block], u: &str) -> &'a Row {
        b.iter()
            .flat_map(|b| &b.rows)
            .find(|r| r.unit == u)
            .unwrap_or_else(|| panic!("{u}"))
    }

    fn get(b: &[Block], u: &str) -> String {
        find(b, u).rounded.clone()
    }

    fn value(b: &[Block], u: &str) -> f64 {
        get(b, u).replace(',', ".").parse().unwrap()
    }

    fn run(q: &str, lang: Lang) -> Vec<Block> {
        let (f, p) = SPEC.parse_query(q);
        assert!(p.is_empty(), "{p:?}");
        compute(&f, lang).unwrap()
    }

    /// Los ejemplos de 2001 usan las tablas de 1980 y aquí van CTL y CPL de 11.1-2004: el MMF
    /// cambia en 0,000003 a lo sumo y el volumen en 0,0002 bbl.
    fn near(x: f64, want: f64, tol: f64) {
        assert!((x - want).abs() < tol * 1.001, "{x} contra {want}");
    }

    const MMF: &str = "Factor del medidor maestro (MMF)";
    const CPV: &str = "Volumen promedio (CPV) (bbl)";

    /// Ejemplo 1, juego I, siguiendo los rótulos de la pantalla.
    #[test]
    fn example_1_by_labels() {
        let f = by_labels(
            &SPEC,
            "mmf",
            &[
                ("°API a 60", "40,7"),
                ("Factor K", "8400"),
                ("Volumen base, BPVmp", "3,38126"),
                ("Coef. cúbico", "26,5"),
                ("Diámetro interior", "10,020"),
                ("Espesor", "0,365"),
                ("Módulo", "28000000"),
                (
                    "Corridas: Tmp",
                    "71,1 94 28402 71,2 100\n71,1 94 28405 71,2 100\n71,2 94 28404 71,3 100\n71,3 94 28404 71,3 100\n71,3 94 28403 71,3 100",
                ),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        near(value(&b, MMF), 1.000348, 3e-6);
        assert_eq!(get(&b, "Rango (%)"), "0,012");
        assert_eq!(get(&b, "Dentro de 0,020 %"), "Sí");
        assert_eq!(b[1].rows.len(), 5);
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 27);
        // Método de datos promedio: ejemplo 4, juego I, con las mismas corridas.
        let b = run(&format!("{EX1_MMF}&met=datos"), Lang::Es);
        near(value(&b, MMF), 1.000369, 3e-6);
        assert_eq!(get(&b, "Rango (%)"), "0,011");
        let (f, _) = SPEC.parse_query(&format!("{EX1_MMF}&met=datos"));
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 6);
    }

    #[test]
    fn example_1_runs_and_base_volume() {
        let b = run(EX1_RUNS, Lang::Es);
        assert_eq!(get(&b, "MMF promedio"), "1,000273");
        assert_eq!(get(&b, "Diferencia entre MMF (%)"), "0,015");
        near(value(&b, CPV), 31.2582, 2e-4);
        for (i, v) in [31.2595, 31.2568, 31.2584].into_iter().enumerate() {
            near(value(&b, &format!("Corrida {}", i + 1)), v, 2e-4);
        }
        assert_eq!(get(&b, "Dentro de 0,020 %"), "Sí");
        let b = run(EX1_BPV, Lang::Es);
        assert_eq!(get(&b, "BPV (bbl)"), "31,2583");
        assert_eq!(get(&b, "Rango (%)"), "0,008");
        assert_eq!(get(&b, "Menor cambio de caudal (%)"), "33,3");
        assert!(b[0].notes.is_empty());
    }

    #[test]
    fn example_2_bidirectional() {
        near(value(&run(EX2_MMF, Lang::Es), MMF), 1.000364, 3e-6);
        let b = run(EX2_RUNS, Lang::Es);
        near(value(&b, CPV), 125.0919, 2e-4);
        near(value(&b, "Ida, promedio"), 62.5252, 2e-4);
        near(value(&b, "Vuelta, promedio"), 62.5668, 2e-4);
        assert_eq!(get(&b, "Rango (%)"), "0,001");
        let q = "?pantalla=medidor-maestro&modo=bpv&juegos=125.0919%0A125.0868%0A125.0858";
        assert_eq!(get(&run(q, Lang::Es), "BPV (bbl)"), "125,0882");
    }

    /// Con agua no entran las tablas de 1980: sale lo impreso.
    #[test]
    fn example_3_water_and_tank() {
        assert_eq!(get(&run(EX3_MMF, Lang::Es), MMF), "0,999975");
        let b = run(EX3_RUNS, Lang::Es);
        assert_eq!(get(&b, "MMF promedio"), "0,999894");
        assert_eq!(get(&b, CPV), "31,2479");
        assert_eq!(get(&b, "Corrida 1"), "31,2492");
        let (f, _) = SPEC.parse_query(EX3_RUNS);
        let s = steps(&f, Lang::Es).unwrap();
        assert_eq!(s.len(), 15);
        assert!(s[1].data.contains("CTDW = 0,999975"));
    }

    #[test]
    fn rules_of_the_standard() {
        let inside = |b: &[Block]| get(b, "Dentro de 0,020 %");
        // Cuatro corridas para el MMF, dos juegos y un cambio de caudal de 10 %.
        let short = EX1_MMF.rsplit_once("%0A").unwrap().0;
        assert!(inside(&run(short, Lang::Es)).starts_with("No"));
        let b = run(
            "?pantalla=medidor-maestro&modo=bpv&juegos=31.2%20600%0A31.3%20660",
            Lang::Es,
        );
        assert!(inside(&b).starts_with("No"));
        assert_eq!(b[0].notes.len(), 1);
        // MMF inicial y final muy distintos.
        let b = run(&EX1_RUNS.replace("mf=1.000197", "mf=1.0007"), Lang::Es);
        assert_eq!(b[0].notes.len(), 1);
        // Un bidireccional con una pasada suelta y un renglón con números de menos.
        for q in [
            EX2_RUNS.rsplit_once("%0A").unwrap().0.to_string(),
            EX1_MMF.replace("%2071.2%20100", ""),
        ] {
            let (f, _) = SPEC.parse_query(&q);
            assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
            assert!(steps(&f, Lang::Es).is_none());
        }
    }
}
