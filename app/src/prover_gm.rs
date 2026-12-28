//! Modo gravimétrico de la pantalla Probador (API MPMS 4.9.4, Anexo A): el agua que desplaza el
//! probador se pesa, en vez de medirse con medidas de prueba. En in, psig y °F o en mm, kPag y °C.

use crate::conv::Row;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, ModForm, Problem, T3, block, fx, lines, localize_cite, need, need_nonneg,
    need_pos, opt_pos, pick, plain, row, step,
};
use crate::steps::Step;
use api_core::mpms4_9_4 as g;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms12_2_4::range_percent;
use api_core::mpms12_2_5::{Expansion, Steel, Wall, within};

pub const MODE: &str = "gravimetrico";
const GM: &[&str] = &[MODE];
const WALLED: &[&str] = &["interno", "externo"];
const CUBICAL: &[&str] = &["interno", "doble", "tanque"];

pub const FIELDS: [Field; 16] = [
    Field::choice(
        "sis",
        ["Unidades", "Units", "Unidades"],
        &[
            ("usc", ["in, psig, °F, ft", "in, psig, °F, ft", "in, psig, °F, ft"]),
            ("si", ["mm, kPag, °C, m", "mm, kPag, °C, m", "mm, kPag, °C, m"]),
        ],
        GM,
    ),
    Field::choice(
        "pg",
        ["Probador", "Prover", "Provador"],
        &[
            (
                "interno",
                [
                    "De desplazamiento, detectores en el tubo",
                    "Displacement, detectors in the pipe",
                    "De deslocamento, detectores no tubo",
                ],
            ),
            (
                "externo",
                [
                    "De desplazamiento, detectores externos",
                    "Displacement, external detectors",
                    "De deslocamento, detectores externos",
                ],
            ),
            (
                "doble",
                [
                    "De desplazamiento, doble pared",
                    "Displacement, double wall",
                    "De deslocamento, parede dupla",
                ],
            ),
            ("tanque", ["Tanque abierto", "Open tank", "Tanque aberto"]),
        ],
        GM,
    ),
    Field::choice(
        "sent",
        ["Sentido", "Direction", "Sentido"],
        &[
            ("uni", ["Unidireccional", "Unidirectional", "Unidirecional"]),
            ("bi", ["Bidireccional", "Bidirectional", "Bidirecional"]),
        ],
        GM,
    )
    .when("pg", &["interno", "externo", "doble"]),
    Field::num(
        "elev",
        [
            "Elevación (ft o m)",
            "Elevation (ft or m)",
            "Elevação (ft ou m)",
        ],
        GM,
    )
    .signed(),
    Field::num(
        "dpes",
        [
            "Densidad de las pesas de campo (g/cm³)",
            "Density of the field weights (g/cm³)",
            "Massa específica dos pesos de campo (g/cm³)",
        ],
        GM,
    ),
    Field::opt(
        "dref",
        [
            "Densidad de las pesas de referencia (g/cm³)",
            "Density of the reference weights (g/cm³)",
            "Massa específica dos pesos de referência (g/cm³)",
        ],
        GM,
    )
    .wide()
    .hint([
        "Las dos salen de los certificados de las pesas. Vacía, la de referencia es 8,0, la que recomienda la norma.",
        "Both come from the certificates of the weights. Left empty, the reference one is 8.0, as the standard recommends.",
        "As duas vêm dos certificados dos pesos. Vazia, a de referência é 8,0, a que a norma recomenda.",
    ]),
    Field::num(
        "gcg",
        [
            "Coef. cúbico, Gc (×10⁻⁶ /°F o /°C)",
            "Cubical coeff., Gc (×10⁻⁶ /°F or /°C)",
            "Coef. cúbico, Gc (×10⁻⁶ /°F ou /°C)",
        ],
        GM,
    )
    .when("pg", CUBICAL)
    .wide(),
    Field::num(
        "gag",
        [
            "Coef. de área, Ga (×10⁻⁶ /°F o /°C)",
            "Area coeff., Ga (×10⁻⁶ /°F or /°C)",
            "Coef. de área, Ga (×10⁻⁶ /°F ou /°C)",
        ],
        GM,
    )
    .when("pg", &["externo"]),
    Field::num(
        "glg",
        [
            "Coef. lineal de la varilla, Gl (×10⁻⁶ /°F o /°C)",
            "Linear coeff. of the shaft, Gl (×10⁻⁶ /°F or /°C)",
            "Coef. linear da haste, Gl (×10⁻⁶ /°F ou /°C)",
        ],
        GM,
    )
    .when("pg", &["externo"]),
    Field::num(
        "idg",
        [
            "Diámetro interior, ID (in o mm)",
            "Inside diameter, ID (in or mm)",
            "Diâmetro interno, ID (in ou mm)",
        ],
        GM,
    )
    .when("pg", WALLED),
    Field::num(
        "wtg",
        [
            "Espesor, WT (in o mm)",
            "Wall thickness, WT (in or mm)",
            "Espessura, WT (in ou mm)",
        ],
        GM,
    )
    .when("pg", WALLED),
    Field::num(
        "eg",
        [
            "Módulo de elasticidad, E (psi o kPa)",
            "Modulus of elasticity, E (psi or kPa)",
            "Módulo de elasticidade, E (psi ou kPa)",
        ],
        GM,
    )
    .when("pg", WALLED)
    .wide(),
    Field::area(
        "gin",
        [
            "Pasadas: masa, Ta, Tp, Pp, K y tiempo por renglón",
            "Passes: mass, Ta, Tp, Pp, K and time per line",
            "Passagens: massa, Ta, Tp, Pp, K e tempo por linha",
        ],
        GM,
    )
    .when("pg", &["interno", "doble"])
    .hint([
        "Masa del agua en la balanza (g), temperatura del aire (Ta) y del probador (Tp), presión en el probador (Pp), conductividad del agua (K, µS/cm; 0 si es destilada) y duración (s). El tiempo es opcional: sirve para revisar el cambio de caudal. En un bidireccional, una ida y su vuelta en renglones seguidos.",
        "Mass of the water on the scale (g), air (Ta) and prover (Tp) temperature, prover pressure (Pp), water conductivity (K, µS/cm; 0 if distilled) and duration (s). Time is optional: it is used to check the change of flow rate. In a bidirectional prover, an out pass and its back pass on consecutive lines.",
        "Massa da água na balança (g), temperatura do ar (Ta) e do provador (Tp), pressão no provador (Pp), condutividade da água (K, µS/cm; 0 se for destilada) e duração (s). O tempo é opcional: serve para conferir a mudança de vazão. Em um bidirecional, uma ida e a sua volta em linhas seguidas.",
    ]),
    Field::area(
        "gex",
        [
            "Pasadas: masa, Ta, Td, Tp, Pp, K y tiempo por renglón",
            "Passes: mass, Ta, Td, Tp, Pp, K and time per line",
            "Passagens: massa, Ta, Td, Tp, Pp, K e tempo por linha",
        ],
        GM,
    )
    .when("pg", &["externo"])
    .hint([
        "Masa del agua en la balanza (g), temperatura del aire (Ta), de la varilla de los detectores (Td) y del probador (Tp), presión en el probador (Pp), conductividad del agua (K, µS/cm; 0 si es destilada) y duración (s). El tiempo es opcional: sirve para revisar el cambio de caudal. En un bidireccional, una ida y su vuelta en renglones seguidos.",
        "Mass of the water on the scale (g), air (Ta), detector shaft (Td) and prover (Tp) temperature, prover pressure (Pp), water conductivity (K, µS/cm; 0 if distilled) and duration (s). Time is optional: it is used to check the change of flow rate. In a bidirectional prover, an out pass and its back pass on consecutive lines.",
        "Massa da água na balança (g), temperatura do ar (Ta), da haste dos detectores (Td) e do provador (Tp), pressão no provador (Pp), condutividade da água (K, µS/cm; 0 se for destilada) e duração (s). O tempo é opcional: serve para conferir a mudança de vazão. Em um bidirecional, uma ida e a sua volta em linhas seguidas.",
    ]),
    Field::area(
        "gta",
        [
            "Llenados: masa, Ta, T del agua y K por renglón",
            "Fills: mass, Ta, water T and K per line",
            "Enchimentos: massa, Ta, T da água e K por linha",
        ],
        GM,
    )
    .when("pg", &["tanque"])
    .hint([
        "Masa del agua en la balanza (g), temperatura del aire (Ta) y del agua (T), y conductividad del agua (K, µS/cm; 0 si es destilada).",
        "Mass of the water on the scale (g), air (Ta) and water (T) temperature, and water conductivity (K, µS/cm; 0 if distilled).",
        "Massa da água na balança (g), temperatura do ar (Ta) e da água (T), e condutividade da água (K, µS/cm; 0 se for destilada).",
    ]),
    Field::opt(
        "bpvant",
        [
            "BPV anterior (gal o L, opcional)",
            "Previous BPV (gal or L, optional)",
            "BPV anterior (gal ou L, opcional)",
        ],
        GM,
    )
    .wide(),
];

const RUN: T3 = ["Corrida", "Run", "Corrida"];
const TRIP: T3 = ["Viaje", "Round trip", "Viagem"];
const FILL: T3 = ["Llenado", "Fill", "Enchimento"];
const OUT: T3 = ["Ida", "Out", "Ida"];
const BACK: T3 = ["Vuelta", "Back", "Volta"];

struct Job {
    setup: g::Setup,
    passes: Vec<(g::Pass, g::PassResult)>,
    /// Duración de cada pasada, s, si se escribió.
    times: Option<Vec<f64>>,
    bidirectional: bool,
    tank: bool,
    /// Volumen de cada corrida: la pasada, o la ida y la vuelta sumadas.
    volumes: Vec<f64>,
}

impl Job {
    fn run_name(&self) -> T3 {
        if self.tank {
            FILL
        } else if self.bidirectional {
            TRIP
        } else {
            RUN
        }
    }

    fn pass_name(&self, lang: Lang, i: usize) -> String {
        if self.bidirectional {
            let t = if i.is_multiple_of(2) { OUT } else { BACK };
            format!("{} {}", pick(lang, &t), i / 2 + 1)
        } else {
            format!("{} {}", pick(lang, &self.run_name()), i + 1)
        }
    }

    /// Volúmenes de las idas (0) o de las vueltas (1).
    fn side(&self, k: usize) -> Vec<f64> {
        let v = self.passes.iter().map(|(_, y)| y.volume);
        v.skip(k).step_by(2).collect()
    }

    /// El menor cambio de caudal entre corridas seguidas, en %.
    fn flow_change(&self) -> Option<f64> {
        let t = self.times.as_ref()?;
        let n = if self.bidirectional { 2 } else { 1 };
        let q: Vec<f64> = t
            .chunks(n)
            .zip(&self.volumes)
            .map(|(t, v)| v / t.iter().sum::<f64>())
            .collect();
        q.windows(2)
            .map(|w| ((w[1] - w[0]) / w[0] * 100.0).abs())
            .reduce(f64::min)
    }

    fn si(&self) -> bool {
        self.setup.system == g::System::Si
    }
}

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

fn job(f: &ModForm, lang: Lang) -> Result<Job, Problem> {
    let kind = f.get("pg");
    let tank = kind == "tanque";
    let expansion = if kind == "externo" {
        Expansion::External {
            area: need_nonneg(f, "gag")? * 1e-6,
            linear: need_nonneg(f, "glg")? * 1e-6,
        }
    } else {
        Expansion::Cubical(need_nonneg(f, "gcg")? * 1e-6)
    };
    let wall = if WALLED.contains(&kind) {
        Wall::Single {
            id: need_pos(f, "idg")?,
            wt: need_pos(f, "wtg")?,
            e: need_pos(f, "eg")?,
        }
    } else {
        Wall::Balanced
    };
    let setup = g::Setup {
        system: if f.get("sis") == "si" {
            g::System::Si
        } else {
            g::System::Usc
        },
        elevation: need(f, "elev")?,
        reference: opt_pos(f, "dref")?.unwrap_or(g::REFERENCE_WEIGHTS),
        weights: need_pos(f, "dpes")?,
        steel: Steel { expansion, wall },
    };
    let (key, count) = match kind {
        "externo" => ("gex", 6),
        "tanque" => ("gta", 4),
        _ => ("gin", 5),
    };
    let l = lines(f.get(key))?;
    if l.is_empty() {
        return Err(Problem::Missing(key));
    }
    let timed = !tank && l[0].len() == count + 1;
    let want = count + usize::from(timed);
    if let Some(i) = l.iter().position(|x| x.len() != want) {
        let (n, got) = (i + 1, l[i].len());
        return Err(Problem::Bad(match lang {
            Lang::Es => format!("El renglón {n} trae {got} números y van {want}."),
            Lang::En => format!("Line {n} has {got} numbers and takes {want}."),
            Lang::Pt => format!("A linha {n} traz {got} números e vão {want}."),
        }));
    }
    let times = timed.then(|| l.iter().map(|x| x[count]).collect::<Vec<f64>>());
    if times.iter().flatten().any(|t| *t <= 0.0) {
        return Err(Problem::NotPositive(key));
    }
    let bidirectional = !tank && f.get("sent") == "bi";
    if bidirectional && l.len() % 2 != 0 {
        return Err(bad(
            lang,
            [
                "En un bidireccional las pasadas van en pares: una ida y su vuelta.",
                "In a bidirectional prover the passes go in pairs: an out pass and its back pass.",
                "Em um bidirecional as passagens vão em pares: uma ida e a sua volta.",
            ],
        ));
    }
    let mut passes = Vec::new();
    for x in &l {
        let p = match (kind, x.as_slice()) {
            ("externo", [mass, air, td, t, p, k, ..]) => g::Pass {
                mass: *mass,
                air: *air,
                shaft: Some(*td),
                t: *t,
                p: *p,
                conductivity: *k,
            },
            ("tanque", [mass, air, t, k]) => g::Pass {
                mass: *mass,
                air: *air,
                shaft: None,
                t: *t,
                p: 0.0,
                conductivity: *k,
            },
            (_, [mass, air, t, p, k, ..]) => g::Pass {
                mass: *mass,
                air: *air,
                shaft: None,
                t: *t,
                p: *p,
                conductivity: *k,
            },
            _ => return Err(Problem::Missing(key)),
        };
        let y = g::pass(&setup, &p).map_err(|_| {
            bad(
                lang,
                [
                    "Con estos datos no sale un volumen: revisa la masa, las densidades de las pesas y la conductividad.",
                    "These data do not give a volume: check the mass, the densities of the weights and the conductivity.",
                    "Com estes dados não sai um volume: confira a massa, as massas específicas dos pesos e a condutividade.",
                ],
            )
        })?;
        passes.push((p, y));
    }
    let v: Vec<f64> = passes.iter().map(|(_, y)| y.volume).collect();
    let volumes = if bidirectional {
        v.chunks(2).map(|c| c.iter().sum()).collect()
    } else {
        v
    };
    Ok(Job {
        setup,
        passes,
        times,
        bidirectional,
        tank,
        volumes,
    })
}

fn ml(lang: Lang, unit: &str, x: f64) -> Row {
    row(lang, unit, r(x, 0.001), 3, x, 5)
}

/// ¿Cumple? Corridas suficientes y cada rango dentro de 0,020 % (§5.2.10 y §A.12).
fn verdict(x: &Job, lang: Lang) -> Vec<Row> {
    let mut ranges = vec![(["Rango (%)", "Range (%)", "Faixa (%)"], &x.volumes)];
    let (a, b) = (x.side(0), x.side(1));
    if x.bidirectional {
        ranges.push((
            ["Rango de ida (%)", "Outbound range (%)", "Faixa de ida (%)"],
            &a,
        ));
        ranges.push((
            [
                "Rango de vuelta (%)",
                "Return range (%)",
                "Faixa de volta (%)",
            ],
            &b,
        ));
    }
    let mut rows = Vec::new();
    let mut inside = true;
    for (t, v) in ranges {
        if let Some(y) = range_percent(v) {
            inside &= within(y);
            rows.push(row(lang, pick(lang, &t), r(y, 0.001), 3, y, 5));
        }
    }
    let min = if x.tank {
        g::TANK_RUNS
    } else {
        g::DISPLACEMENT_RUNS
    };
    let text = if x.volumes.len() < min {
        match lang {
            Lang::Es => format!("No: hacen falta {min} en fila"),
            Lang::En => format!("No: {min} in a row are needed"),
            Lang::Pt => format!("Não: são necessários {min} em sequência"),
        }
    } else {
        pick(
            lang,
            &if inside {
                ["Sí", "Yes", "Sim"]
            } else {
                ["No", "No", "Não"]
            },
        )
        .to_string()
    };
    rows.push(plain(
        pick(
            lang,
            &["Dentro de 0,020 %", "Within 0.020 %", "Dentro de 0,020 %"],
        ),
        text,
    ));
    rows
}

pub fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let x = job(f, lang)?;
    let previous = opt_pos(f, "bpvant")?;
    let raw = x.volumes.iter().sum::<f64>() / x.volumes.len() as f64;
    let b = g::bpv(&x.volumes).ok_or(Problem::Missing("gin"))?;
    let mut rows = vec![row(lang, "BPV (mL)", b, 3, raw, 5)];
    // Los decimales de los Anexos B y C.
    let (litres, gallons, barrels) = (b / 1000.0, b / g::ML_PER_GAL, b / g::ML_PER_BBL);
    if x.si() {
        rows.push(row(lang, "BPV (L)", r(litres, 0.001), 3, litres, 6));
        rows.push(row(lang, "BPV (m³)", r(b / 1e6, 1e-6), 6, b / 1e6, 9));
    } else {
        rows.push(row(lang, "BPV (gal)", r(gallons, 1e-4), 4, gallons, 6));
        rows.push(row(lang, "BPV (bbl)", r(barrels, 1e-6), 6, barrels, 8));
    }
    rows.extend(verdict(&x, lang));
    if let Some(q) = previous {
        let d = (if x.si() { litres } else { gallons } - q) / q * 100.0;
        rows.push(row(
            lang,
            p([
                "Cambio desde el BPV anterior (%)",
                "Change from the previous BPV (%)",
                "Mudança desde o BPV anterior (%)",
            ]),
            r(d, 1e-4),
            4,
            d,
            6,
        ));
    }
    let change = x.flow_change();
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
    let title: T3 = if x.si() {
        [
            "Volumen base a 15 °C y 0 kPag",
            "Base volume at 15 °C and 0 kPag",
            "Volume base a 15 °C e 0 kPag",
        ]
    } else {
        [
            "Volumen base a 60 °F y 0 psig",
            "Base volume at 60 °F and 0 psig",
            "Volume base a 60 °F e 0 psig",
        ]
    };
    let (lo, hi) = g::WATER_RANGE_C;
    let hot = x
        .passes
        .iter()
        .any(|(q, _)| !(lo..=hi).contains(&x.setup.system.to_c(q.t)));
    let salty = x
        .passes
        .iter()
        .any(|(q, _)| q.conductivity >= g::MAX_CONDUCTIVITY);
    let first = block(lang, &title, rows)
        .with_note_if(
            change.is_some_and(|q| q < g::FLOW_CHANGE),
            p([
                "El caudal debe cambiar 25 % o más entre una corrida y la siguiente (§5.2.9).",
                "The flow rate must change by 25 % or more between one run and the next (§5.2.9).",
                "A vazão deve mudar 25 % ou mais entre uma corrida e a seguinte (§5.2.9).",
            ]),
        )
        .with_note_if(
            hot,
            p([
                "Alguna temperatura del agua queda fuera de 1 a 40 °C, el rango de la ecuación de densidad (§A.4).",
                "A water temperature is outside 1 to 40 °C, the range of the density equation (§A.4).",
                "Alguma temperatura da água fica fora de 1 a 40 °C, a faixa da equação da massa específica (§A.4).",
            ]),
        )
        .with_note_if(
            salty,
            p([
                "La conductividad del agua debe ser menor de 1000 µS/cm (§A.5).",
                "The conductivity of the water must be under 1000 µS/cm (§A.5).",
                "A condutividade da água deve ser menor que 1000 µS/cm (§A.5).",
            ]),
        );
    let mut each = Vec::new();
    for (i, v) in x.volumes.iter().enumerate() {
        each.push(ml(lang, &format!("{} {}", p(x.run_name()), i + 1), *v));
        if x.bidirectional {
            for k in [2 * i, 2 * i + 1] {
                each.push(ml(lang, &x.pass_name(lang, k), x.passes[k].1.volume));
            }
        }
    }
    let each_title: T3 = if x.tank {
        [
            "Volumen de cada llenado (mL)",
            "Volume of each fill (mL)",
            "Volume de cada enchimento (mL)",
        ]
    } else {
        [
            "Volumen de cada corrida (mL)",
            "Volume of each run (mL)",
            "Volume de cada corrida (mL)",
        ]
    };
    Ok(vec![first, block(lang, &each_title, each)])
}

pub fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let x = job(f, lang).ok()?;
    let s = |s: &str| localize_cite(lang, &format!("MPMS 4.9.4 {s}"));
    let (tu, pu, lu) = if x.si() {
        ("°C", "kPag", "m")
    } else {
        ("°F", "psig", "ft")
    };
    let typed = |k: &str| crate::i18n::n(lang, f.get(k).trim());
    let mut out = Vec::new();
    for (i, (q, y)) in x.passes.iter().enumerate() {
        let name = x.pass_name(lang, i);
        let mut add = |t: T3, sec: &str, data: String, v: f64, dec: usize, unit: &str| {
            out.push(step(
                &format!("{name}, {}", pick(lang, &t)),
                &s(sec),
                data,
                v,
                dec,
                unit,
            ));
        };
        let tp = format!("{} {tu}", fx(lang, q.t, 1));
        add(
            [
                "densidad del aire",
                "density of the air",
                "massa específica do ar",
            ],
            "§A.2",
            format!(
                "{} {lu}; Ta = {} {tu}",
                fx(lang, x.setup.elevation, 1),
                fx(lang, q.air, 1)
            ),
            g::air_density(x.setup.system, x.setup.elevation, q.air),
            8,
            "g/cm³",
        );
        add(
            [
                "densidad del agua",
                "density of the water",
                "massa específica da água",
            ],
            if q.conductivity > 0.0 {
                "§A.4 y §A.5"
            } else {
                "§A.4"
            },
            if q.conductivity > 0.0 {
                format!("{tp}; {} µS/cm", fx(lang, q.conductivity, 1))
            } else {
                format!("{tp}; {}", p(["destilada", "distilled", "destilada"]))
            },
            y.water,
            8,
            "g/cm³",
        );
        add(
            [
                "corrección por el empuje del aire (CBW)",
                "air buoyancy correction (CBW)",
                "correção pelo empuxo do ar (CBW)",
            ],
            "§A.3",
            format!(
                "{} {}; {} {} g/cm³",
                p(["pesas de campo", "field weights", "pesos de campo"]),
                typed("dpes"),
                p(["de referencia", "reference", "de referência"]),
                crate::i18n::n(lang, x.setup.reference.to_string()),
            ),
            y.cbw,
            6,
            "",
        );
        add(
            ["masa corregida", "corrected mass", "massa corrigida"],
            "§A.6",
            format!("{} g; CBW", crate::i18n::n(lang, q.mass.to_string())),
            y.true_mass,
            3,
            "g",
        );
        add(
            [
                "volumen a la temperatura de la prueba",
                "volume at the test temperature",
                "volume à temperatura do ensaio",
            ],
            "§A.7",
            p([
                "masa corregida; densidad del agua",
                "corrected mass; density of the water",
                "massa corrigida; massa específica da água",
            ])
            .to_string(),
            y.dispensed,
            3,
            "mL",
        );
        add(
            ["CTSp", "CTSp", "CTSp"],
            "§A.8.1 y §A.8.4",
            match q.shaft {
                Some(td) => format!(
                    "Tp = {tp}; Td = {} {tu}; Ga = {}; Gl = {} ×10⁻⁶ /{tu}",
                    fx(lang, td, 1),
                    typed("gag"),
                    typed("glg")
                ),
                None => format!("{tp}; Gc = {} ×10⁻⁶ /{tu}", typed("gcg")),
            },
            y.ctsp,
            6,
            "",
        );
        if !x.tank {
            let pp = format!("Pp = {} {pu}", fx(lang, q.p, 1));
            let walled = matches!(x.setup.steel.wall, Wall::Single { .. });
            add(
                ["CPSp", "CPSp", "CPSp"],
                "§A.8.2",
                if walled {
                    format!(
                        "{pp}; ID = {}; WT = {}; E = {}",
                        typed("idg"),
                        typed("wtg"),
                        typed("eg")
                    )
                } else {
                    p([
                        "doble pared: va en 1",
                        "double wall: it is 1",
                        "parede dupla: vale 1",
                    ])
                    .to_string()
                },
                y.cpsp,
                6,
                "",
            );
            add(["CPLp", "CPLp", "CPLp"], "§A.8.3", pp, y.cplp, 6, "");
        }
        add(
            [
                "volumen de referencia (WDzb)",
                "reference volume (WDzb)",
                "volume de referência (WDzb)",
            ],
            "§A.9 y §A.10",
            if x.tank {
                "CTSp".to_string()
            } else {
                "CTSp; CPSp; CPLp".to_string()
            },
            y.volume,
            3,
            "mL",
        );
    }
    if x.bidirectional {
        for (i, v) in x.volumes.iter().enumerate() {
            out.push(step(
                &format!("{} {}", p(TRIP), i + 1),
                &s("§A.11.2"),
                format!(
                    "{} + {} mL",
                    fx(lang, x.passes[2 * i].1.volume, 3),
                    fx(lang, x.passes[2 * i + 1].1.volume, 3)
                ),
                *v,
                3,
                "mL",
            ));
        }
    }
    let count = format!(
        "{} {}",
        x.volumes.len(),
        p(["volúmenes", "volumes", "volumes"])
    );
    if let Some(v) = range_percent(&x.volumes) {
        out.push(step(
            p([
                "Rango de repetibilidad",
                "Repeatability range",
                "Faixa de repetibilidade",
            ]),
            &s("§A.12"),
            count.clone(),
            v,
            5,
            "%",
        ));
    }
    out.push(step(
        p([
            "BPV: promedio de los volúmenes aceptados",
            "BPV: average of the accepted volumes",
            "BPV: média dos volumes aceitos",
        ]),
        &s("§A.13"),
        count,
        g::bpv(&x.volumes)?,
        3,
        "mL",
    ));
    Some(out)
}

/// Anexo C (USC): imprime 151 054,991 mL, 39,9045 gal y 0,950107 bbl.
#[cfg(test)]
pub const EX_C: &str = "?pantalla=probador&modo=gravimetrico&sis=usc&pg=externo&elev=1440&dpes=7.20&dref=7.84&gag=19.2&glg=6.2&idg=20.501&wtg=2.525&eg=28000000&gex=150698%2077%2077%2068%2034%2025%20345%0A150694%2077%2077%2068%2034%2026%20783%0A150690%2077%2077%2068%2034%2027%20302&bpvant=39.9029";
/// Anexo B (SI): imprime 151 051,214 mL. Ga y Gl son los del Anexo C por 1,8, como en su CTS.
#[cfg(test)]
pub const EX_B: &str = "?pantalla=probador&modo=gravimetrico&sis=si&pg=externo&elev=438.9&dpes=7.20&dref=7.84&gag=34.56&glg=11.16&idg=520.73&wtg=64.12&eg=193000000&gex=150698%2025%2025%2020%20234%2025%20345%0A150694%2025%2025%2020%20234%2026%20783%0A150690%2025%2025%2020%20234%2027%20302&bpvant=151.044";
/// Anexo F: tanque de 40 galones con agua destilada.
#[cfg(test)]
pub const EX_F: &str = "?pantalla=probador&modo=gravimetrico&sis=usc&pg=tanque&elev=1440&dpes=7.20&dref=7.84&gcg=1.86&gta=150698%2077%2068%200%0A150694%2077%2068%200&bpvant=39.9228";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prover::SPEC;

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
        (SPEC.compute)(&f, lang).unwrap()
    }

    /// Anexo C siguiendo los rótulos de la pantalla.
    #[test]
    fn annex_c_by_labels() {
        let mut f = SPEC.form();
        f.set("modo", MODE.to_string());
        f.set("pg", "externo".to_string());
        let pairs = [
            ("Elevación", "1440"),
            ("pesas de campo", "7,20"),
            ("pesas de referencia", "7,84"),
            ("Coef. de área", "19,2"),
            ("Coef. lineal", "6,2"),
            ("Diámetro interior", "20,501"),
            ("Espesor", "2,525"),
            ("Módulo", "28000000"),
            (
                "Pasadas: masa",
                "150698 77 77 68 34 25 345\n150694 77 77 68 34 26 783\n150690 77 77 68 34 27 302",
            ),
            ("BPV anterior", "39,9029"),
        ];
        for (text, value) in pairs {
            let hits: Vec<_> = SPEC
                .visible(&f)
                .into_iter()
                .filter(|x| x.label[0].contains(text))
                .collect();
            assert_eq!(hits.len(), 1, "{text}");
            f.set(hits[0].key, value.to_string());
        }
        let from_link = compute(&SPEC.parse_query(EX_C).0, Lang::Es).unwrap();
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(b, from_link);
        for (u, v) in [
            ("BPV (mL)", "151054,991"),
            ("BPV (gal)", "39,9045"),
            ("BPV (bbl)", "0,950107"),
            ("Rango (%)", "0,005"),
            ("Dentro de 0,020 %", "Sí"),
            ("Cambio desde el BPV anterior (%)", "0,0040"),
            ("Corrida 1", "151059,085"),
            ("Corrida 3", "151050,898"),
        ] {
            assert_eq!(get(&b, u), v, "{u}");
        }
        assert!(b[0].notes.is_empty());
        let s = steps(&f, Lang::Es).unwrap();
        assert_eq!(s.len(), 29);
        assert!(s.iter().any(|x| x.what == "Corrida 2, CPSp"));
    }

    #[test]
    fn annex_b_and_tank() {
        let b = run(EX_B, Lang::Es);
        assert_eq!(get(&b, "BPV (mL)"), "151051,214");
        assert_eq!(get(&b, "BPV (L)"), "151,051");
        assert_eq!(get(&b, "BPV (m³)"), "0,151051");
        assert_eq!(get(&b, "Cambio desde el BPV anterior (%)"), "0,0048");
        // Anexo F: el llenado 1 da 0,1 mL menos de lo impreso, que no sale de sus datos.
        let b = run(EX_F, Lang::Es);
        assert_eq!(get(&b, "Llenado 1"), "151116,030");
        assert_eq!(get(&b, "Dentro de 0,020 %"), "Sí");
    }

    #[test]
    fn bidirectional_and_rules() {
        let q = EX_C.replace("&elev", "&sent=bi&elev");
        let (f, _) = SPEC.parse_query(&q);
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
        assert!(steps(&f, Lang::Es).is_none());
        // Tres idas y tres vueltas con los mismos datos: el viaje suma las dos.
        let base = q.split_once("&bpvant").unwrap().0;
        let rows = base.split_once("gex=").unwrap().1;
        let b = run(&format!("{base}%0A{rows}"), Lang::Es);
        assert_eq!(get(&b, "Ida 1"), "151059,085");
        assert_eq!(get(&b, "Vuelta 1"), "151054,991");
        assert_eq!(get(&b, "Viaje 1"), "302114,076");
        assert_eq!(get(&b, "Rango de ida (%)"), "0,005");
        // Dos corridas, y un cambio de caudal de menos de 25 %.
        let two = EX_C.replace("%0A150690%2077%2077%2068%2034%2027%20302", "");
        let b = run(&two.replace("%20783", "%20350"), Lang::Es);
        assert!(get(&b, "Dentro de 0,020 %").starts_with("No"));
        assert_eq!(b[0].notes.len(), 1);
        // Agua a 45 °C y con mucha sal.
        let b = run(
            &EX_C
                .replace("%2068%20", "%20113%20")
                .replace("%2025%20345", "%201200%20345"),
            Lang::Es,
        );
        assert_eq!(b[0].notes.len(), 2);
        // Doble pared: sin ID, WT ni E, CPSp va en 1.
        let q = "?pantalla=probador&modo=gravimetrico&pg=doble&elev=0&dpes=8&gcg=18.6&gin=150698%2077%2068%2034%200";
        let (f, _) = SPEC.parse_query(q);
        assert!(
            steps(&f, Lang::Es)
                .unwrap()
                .iter()
                .any(|x| x.what.ends_with("CPSp") && x.value == 1.0)
        );
    }
}
