//! Pantalla Aforo de tanques (API MPMS 2.2A, 2019): intervalo de recalibración, circunferencia
//! medida a interior, volumen por pulgada de cada anillo, corrección de la cinta de trabajo,
//! temperatura de la lámina e inclinación.

use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, lines, localize_cite, need, need_count,
    need_nonneg, need_pos, norm_problem, num, odd, odd_ambient, odd_liquid, pick, plain, row, step,
};
use crate::steps::Step;
use api_core::mpms2_2a as c;

const INTERVAL: &[&str] = &["intervalo"];
const CIRC: &[&str] = &["circunferencia"];
const RINGS_MODE: &[&str] = &["anillos"];
const TAPE: &[&str] = &["cinta"];
const SHELL: &[&str] = &["lamina"];
const TILT: &[&str] = &["inclinacion"];
const RISES: &[&str] = &["platina", "traslapo"];

static FIELDS: [Field; 29] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            (
                "intervalo",
                [
                    "Años hasta la próxima calibración",
                    "Years to the next calibration",
                    "Anos até a próxima calibração",
                ],
            ),
            (
                "circunferencia",
                [
                    "Circunferencia medida a interior",
                    "Measured to internal circumference",
                    "Circunferência medida para interna",
                ],
            ),
            (
                "anillos",
                [
                    "Volumen por pulgada de cada anillo",
                    "Volume per inch of each ring",
                    "Volume por polegada de cada anel",
                ],
            ),
            (
                "cinta",
                [
                    "Corrección de la cinta de trabajo",
                    "Working tape correction",
                    "Correção da trena de trabalho",
                ],
            ),
            (
                "lamina",
                [
                    "Temperatura de la lámina (Anexo D)",
                    "Shell temperature (Annex D)",
                    "Temperatura do costado (Anexo D)",
                ],
            ),
            (
                "inclinacion",
                [
                    "Inclinación del tanque",
                    "Tank tilt",
                    "Inclinação do tanque",
                ],
            ),
        ],
        &[],
    ),
    // Intervalo de recalibración.
    Field::num(
        "vl1",
        [
            "Tabla anterior, nivel bajo (VL1)",
            "Previous table, low level (VL1)",
            "Tabela anterior, nível baixo (VL1)",
        ],
        INTERVAL,
    )
    .qty(),
    Field::num(
        "vh1",
        [
            "Tabla anterior, nivel alto (VH1)",
            "Previous table, high level (VH1)",
            "Tabela anterior, nível alto (VH1)",
        ],
        INTERVAL,
    )
    .qty(),
    Field::num(
        "vl2",
        [
            "Tabla nueva, nivel bajo (VL2)",
            "New table, low level (VL2)",
            "Tabela nova, nível baixo (VL2)",
        ],
        INTERVAL,
    )
    .qty(),
    Field::num(
        "vh2",
        [
            "Tabla nueva, nivel alto (VH2)",
            "New table, high level (VH2)",
            "Tabela nova, nível alto (VH2)",
        ],
        INTERVAL,
    )
    .qty()
    .hint([
        "Volúmenes a los mismos dos niveles en las dos tablas: 12 in dentro de cada extremo de la zona uniforme. Antes, lleva las dos a la misma temperatura de lámina. Las dos salen de calibraciones, no de un recálculo (A.3.3).",
        "Volumes at the same two levels in both tables: 12 in inside each end of the uniform zone. First bring both to the same shell temperature. Both come from calibrations, not from a recomputation (A.3.3).",
        "Volumes nos mesmos dois níveis das duas tabelas: 12 in dentro de cada extremo da zona uniforme. Antes, leve as duas à mesma temperatura do costado. As duas vêm de calibrações, não de um recálculo (A.3.3).",
    ]),
    // Circunferencia.
    Field::num(
        "c",
        [
            "Circunferencia medida (ft)",
            "Measured circumference (ft)",
            "Circunferência medida (ft)",
        ],
        CIRC,
    ),
    Field::num(
        "t",
        [
            "Espesor de la lámina (in)",
            "Plate thickness (in)",
            "Espessura da chapa (in)",
        ],
        CIRC,
    ),
    Field::opt(
        "cinta",
        [
            "Corrección de la cinta (ft, opcional)",
            "Tape correction (ft, optional)",
            "Correção da trena (ft, opcional)",
        ],
        CIRC,
    )
    .signed()
    .wide()
    .hint([
        "Lo que la cinta de trabajo lee de más frente a la maestra; se resta.",
        "What the working tape over-reads against the master tape; it is subtracted.",
        "O que a trena de trabalho lê a mais em relação à mestra; é subtraído.",
    ]),
    Field::choice(
        "salto",
        [
            "Lo que separa la cinta de la lámina",
            "What lifts the tape off the shell",
            "O que afasta a trena da chapa",
        ],
        &[
            (
                "no",
                [
                    "Nada (junta a tope)",
                    "Nothing (butt weld)",
                    "Nada (junta de topo)",
                ],
            ),
            (
                "platina",
                [
                    "Platinas u otros salientes",
                    "Butt straps or projections",
                    "Cobrejuntas ou ressaltos",
                ],
            ),
            ("traslapo", ["Traslapos", "Lap joints", "Juntas sobrepostas"]),
        ],
        CIRC,
    ),
    Field::num(
        "ns",
        [
            "Cuántos por anillo",
            "How many per ring",
            "Quantos por anel",
        ],
        CIRC,
    )
    .when("salto", RISES),
    Field::num(
        "es",
        [
            "Espesor del saliente (in)",
            "Projection thickness (in)",
            "Espessura do ressalto (in)",
        ],
        CIRC,
    )
    .when("salto", RISES),
    Field::num(
        "as",
        [
            "Ancho de la platina (in)",
            "Strap width (in)",
            "Largura do cobrejunta (in)",
        ],
        CIRC,
    )
    .when("salto", &["platina"]),
    Field::num(
        "dn",
        [
            "Diámetro nominal (ft)",
            "Nominal diameter (ft)",
            "Diâmetro nominal (ft)",
        ],
        CIRC,
    )
    .when("salto", RISES),
    Field::opt(
        "g1",
        [
            "DR del líquido al medir (opcional)",
            "Liquid RD when strapped (optional)",
            "DR do líquido ao medir (opcional)",
        ],
        CIRC,
    ),
    Field::opt(
        "h1",
        [
            "Altura sobre la medida (ft)",
            "Head above the strap (ft)",
            "Altura sobre a medida (ft)",
        ],
        CIRC,
    ),
    Field::opt(
        "g2",
        [
            "DR del líquido de servicio (opcional)",
            "Service liquid RD (optional)",
            "DR do líquido de serviço (opcional)",
        ],
        CIRC,
    ),
    Field::opt(
        "h2",
        [
            "Altura con el anillo lleno (ft)",
            "Head with the ring full (ft)",
            "Altura com o anel cheio (ft)",
        ],
        CIRC,
    )
    .hint([
        "Las alturas van desde la medida hacia arriba: hasta el nivel al medir y hasta el tope del anillo. La densidad relativa es la observada del líquido. En un tanque remachado, deja vacía esta corrección en la circunferencia de abajo del primer anillo (B.1.4). En tanques de menos de 500 bbl no hace falta (§19.6).",
        "Heads go up from the strap: to the level when strapped and to the top of the ring. Relative density is the observed one of the liquid. On a riveted tank, leave this correction blank for the bottom circumference of the first ring (B.1.4). Not needed in tanks under 500 bbl (§19.6).",
        "As alturas vão da medida para cima: até o nível ao medir e até o topo do anel. A densidade relativa é a observada do líquido. Em um tanque rebitado, deixe esta correção vazia na circunferência de baixo do primeiro anel (B.1.4). Em tanques de menos de 500 bbl não é necessária (§19.6).",
    ]),
    // Anillos.
    Field::area(
        "anillos",
        [
            "Anillos: circunferencia (ft), espesor (in) y alto (in) por renglón",
            "Rings: circumference (ft), thickness (in) and height (in) per line",
            "Anéis: circunferência (ft), espessura (in) e altura (in) por linha",
        ],
        RINGS_MODE,
    )
    .hint([
        "De abajo hacia arriba. La circunferencia es la interior del anillo lleno: el promedio de la de abajo y la de arriba. Si la de arriba se midió en el anillo siguiente, suma o resta la deducción por espesor según cuál encaja por dentro (B.1.7).",
        "From bottom to top. The circumference is the internal one, ring full: the mean of the lower and the upper one. If the upper one was measured on the next ring, add or subtract the thickness deduction depending on which ring fits inside (B.1.7).",
        "De baixo para cima. A circunferência é a interna do anel cheio: a média da de baixo e da de cima. Se a de cima foi medida no anel seguinte, some ou subtraia a dedução pela espessura conforme qual encaixa por dentro (B.1.7).",
    ]),
    Field::num(
        "g",
        [
            "Densidad relativa del líquido",
            "Relative density of the liquid",
            "Densidade relativa do líquido",
        ],
        RINGS_MODE,
    )
    .wide(),
    // Cinta de trabajo.
    Field::num(
        "ct",
        [
            "Lectura con la cinta de trabajo (ft)",
            "Working tape reading (ft)",
            "Leitura com a trena de trabalho (ft)",
        ],
        TAPE,
    ),
    Field::num(
        "cm",
        [
            "Lectura con la cinta maestra (ft)",
            "Master tape reading (ft)",
            "Leitura com a trena mestra (ft)",
        ],
        TAPE,
    ),
    Field::num(
        "cert",
        [
            "Largo real de la maestra por cada 100 ft (ft)",
            "Actual master tape length per 100 ft (ft)",
            "Comprimento real da mestra a cada 100 ft (ft)",
        ],
        TAPE,
    ),
    Field::opt(
        "tc",
        [
            "Temperatura del certificado (°F, opcional, 68)",
            "Certificate temperature (°F, optional, 68)",
            "Temperatura do certificado (°F, opcional, 68)",
        ],
        TAPE,
    )
    .signed()
    .hint([
        "Las dos cintas sobre la misma circunferencia del tanque. El largo real sale del certificado de la maestra, a la tensión usada.",
        "Both tapes on the same tank circumference. The actual length comes from the master tape certificate, at the tension used.",
        "As duas trenas sobre a mesma circunferência do tanque. O comprimento real vem do certificado da mestra, na tensão usada.",
    ]),
    // Temperatura de la lámina.
    Field::num(
        "v",
        [
            "Volumen de la tabla",
            "Volume from the table",
            "Volume da tabela",
        ],
        SHELL,
    )
    .qty(),
    Field::num(
        "tl",
        [
            "Temperatura del líquido (°F)",
            "Liquid temperature (°F)",
            "Temperatura do líquido (°F)",
        ],
        SHELL,
    )
    .signed(),
    Field::choice(
        "aislado",
        [
            "Tanque aislado",
            "Insulated tank",
            "Tanque isolado",
        ],
        &[
            ("no", ["No", "No", "Não"]),
            ("si", ["Sí", "Yes", "Sim"]),
        ],
        SHELL,
    )
    .narrow(),
    Field::num(
        "ta",
        [
            "Temperatura ambiente (°F)",
            "Ambient temperature (°F)",
            "Temperatura ambiente (°F)",
        ],
        SHELL,
    )
    .signed()
    .when("aislado", &["no"]),
    Field::opt(
        "tt",
        [
            "Temperatura de líquido de la tabla (°F, opcional, tabla a 60 °F)",
            "Liquid temperature of the table (°F, optional, table at 60 °F)",
            "Temperatura do líquido da tabela (°F, opcional, tabela a 60 °F)",
        ],
        SHELL,
    )
    .signed()
    .wide()
    .hint([
        "Solo si la tabla ya se calculó para un producto caliente.",
        "Only if the table was already computed for a hot product.",
        "Só se a tabela já foi calculada para um produto quente.",
    ]),
    // Inclinación.
    Field::num(
        "inc",
        [
            "Inclinación (ft por cada 100 ft de altura)",
            "Tilt (ft per 100 ft of height)",
            "Inclinação (ft por 100 ft de altura)",
        ],
        TILT,
    )
    .wide(),
];

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

const SHELL_USE: T3 = [
    "El factor es para acero de bajo carbono; el inoxidable necesita otro (§19.7). Para liquidar un tanque usa el CTSh de MPMS 12.1.1, en la calculadora Tanque.",
    "The factor is for low-carbon steel; stainless needs another one (§19.7). To settle a tank use the CTSh of MPMS 12.1.1, in the Tank calculator.",
    "O fator é para aço de baixo carbono; o inoxidável precisa de outro (§19.7). Para liquidar um tanque use o CTSh da MPMS 12.1.1, na calculadora Tanque.",
];

fn recalibration(f: &ModForm, lang: Lang) -> Result<c::Recalibration, Problem> {
    c::recalibration(
        need_nonneg(f, "vl1")?,
        need_nonneg(f, "vh1")?,
        need_nonneg(f, "vl2")?,
        need_nonneg(f, "vh2")?,
    )
    .map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "En cada tabla, el volumen del nivel alto debe ser mayor que el del nivel bajo.",
                    "In each table, the high-level volume must be greater than the low-level one.",
                    "Em cada tabela, o volume do nível alto deve ser maior que o do nível baixo.",
                ],
            ),
        )
    })
}

/// Densidad relativa y altura van juntas: las dos o ninguna.
fn liquid(f: &ModForm, g: &'static str, h: &'static str) -> Result<Option<(f64, f64)>, Problem> {
    if f.get(g).trim().is_empty() && f.get(h).trim().is_empty() {
        return Ok(None);
    }
    Ok(Some((need_pos(f, g)?, need_nonneg(f, h)?)))
}

fn strapped(f: &ModForm) -> Result<c::Strapped, Problem> {
    let salto = f.get("salto");
    let rise = match salto {
        "platina" => c::TapeRise::ButtStrap {
            count: need_count(f, "ns", 0, 999)? as f64,
            rise: need_nonneg(f, "es")?,
            width: need_nonneg(f, "as")?,
        },
        "traslapo" => c::TapeRise::LapJoint {
            count: need_count(f, "ns", 0, 999)? as f64,
            rise: need_nonneg(f, "es")?,
        },
        _ => c::TapeRise::None,
    };
    Ok(c::Strapped {
        measured: need_pos(f, "c")?,
        thickness: need_pos(f, "t")?,
        tape: num(f, "cinta", false)?.unwrap_or(0.0),
        rise,
        diameter: if RISES.contains(&salto) {
            Some(need_pos(f, "dn")? * 12.0)
        } else {
            None
        },
        liquid: liquid(f, "g1", "h1")?,
        service: liquid(f, "g2", "h2")?,
    })
}

fn circumference(f: &ModForm, lang: Lang) -> Result<(c::Strapped, c::Corrected), Problem> {
    let x = strapped(f)?;
    let y = c::correct_circumference(&x).map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Las correcciones pasan de la circunferencia medida: revisa las unidades.",
                    "The corrections exceed the measured circumference: check the units.",
                    "As correções passam da circunferência medida: confira as unidades.",
                ],
            ),
        )
    })?;
    Ok((x, y))
}

fn shell(f: &ModForm, lang: Lang) -> Result<(Vec<c::Ring>, f64, c::Shell), Problem> {
    let l = lines(f.get("anillos"))?;
    if l.is_empty() {
        return Err(Problem::Missing("anillos"));
    }
    let msg = [
        "Cada renglón lleva tres números mayores que cero: circunferencia (ft), espesor (in) y alto (in).",
        "Each line takes three numbers greater than zero: circumference (ft), thickness (in) and height (in).",
        "Cada linha leva três números maiores que zero: circunferência (ft), espessura (in) e altura (in).",
    ];
    if l.iter().any(|x| x.len() != 3) {
        return Err(bad(lang, msg));
    }
    let rings: Vec<c::Ring> = l
        .iter()
        .map(|x| c::Ring {
            circumference: x[0],
            thickness: x[1],
            height: x[2],
        })
        .collect();
    let g = need_pos(f, "g")?;
    let s = c::shell(&rings, g).map_err(|e| norm_problem(lang, &e, pick(lang, &msg)))?;
    Ok((rings, g, s))
}

fn tape(f: &ModForm, lang: Lang) -> Result<c::TapeCorrection, Problem> {
    c::tape_correction(
        need_pos(f, "ct")?,
        need_pos(f, "cm")?,
        need_pos(f, "cert")?,
        num(f, "tc", false)?.unwrap_or(68.0),
    )
    .map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Revisa las lecturas.",
                    "Check the readings.",
                    "Confira as leituras.",
                ],
            ),
        )
    })
}

fn shell_temp(f: &ModForm, lang: Lang) -> Result<c::ShellTemperature, Problem> {
    let ambient = if f.get("aislado") == "si" {
        None
    } else {
        Some(need(f, "ta")?)
    };
    c::shell_correction(
        need_nonneg(f, "v")?,
        need(f, "tl")?,
        ambient,
        num(f, "tt", false)?,
    )
    .map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Revisa las temperaturas.",
                    "Check the temperatures.",
                    "Confira as temperaturas.",
                ],
            ),
        )
    })
}

fn ring_name(lang: Lang, i: usize) -> String {
    format!("{} {}", pick(lang, &["Anillo", "Ring", "Anel"]), i + 1)
}

const INTERNAL: T3 = [
    "Circunferencia interior (ft)",
    "Internal circumference (ft)",
    "Circunferência interna (ft)",
];
const SHIFT: T3 = [
    "Corrimiento de volumen (%)",
    "Volume shift (%)",
    "Deslocamento de volume (%)",
];
const FULL: T3 = [
    "Interior con el anillo lleno (ft)",
    "Internal, ring full (ft)",
    "Interna com o anel cheio (ft)",
];

/// Datos que calculan pero no parecen de un tanque, por su rótulo.
fn odd_data(f: &ModForm, lang: Lang) -> Vec<&'static str> {
    let get = |k: &'static str| num(f, k, false).ok().flatten();
    let label = |k: &str| SPEC.label(lang, k);
    // Densidad relativa de crudos, productos o agua.
    let gravity = |k: &'static str| get(k).is_some_and(|x| !(0.4..=1.3).contains(&x));
    let mut out = Vec::new();
    match f.get("modo") {
        "circunferencia" => {
            for (g, h) in [("g1", "h1"), ("g2", "h2")] {
                if gravity(g) {
                    out.push(label(g));
                }
                // Ninguna pared pasa de unos 100 ft.
                if get(h).is_some_and(|x| x > 150.0) {
                    out.push(label(h));
                }
            }
        }
        "anillos" => {
            if gravity("g") {
                out.push(label("g"));
            }
            // Los anillos de un tanque difieren en décimas de pie.
            let c = lines(f.get("anillos")).unwrap_or_default();
            let c = c.iter().filter_map(|x| x.first().copied());
            let (lo, hi) = c.fold((f64::INFINITY, 0.0), |(a, b): (f64, f64), x| {
                (a.min(x), b.max(x))
            });
            if hi > lo * 1.05 {
                out.push(pick(
                    lang,
                    &[
                        "Circunferencia de los anillos",
                        "Ring circumferences",
                        "Circunferência dos anéis",
                    ],
                ));
            }
        }
        "cinta" => {
            // La misma circunferencia con dos cintas: difieren en centésimas de pie.
            if get("ct")
                .zip(get("cm"))
                .is_some_and(|(a, b)| (a / b - 1.0).abs() > 0.01)
            {
                out.push(label("cm"));
            }
            if get("cert").is_some_and(|x| (x - 100.0).abs() > 1.0) {
                out.push(label("cert"));
            }
        }
        "lamina" => {
            for k in ["tl", "tt"] {
                if get(k).is_some_and(odd_liquid) {
                    out.push(label(k));
                }
            }
            if f.get("aislado") != "si" && get("ta").is_some_and(odd_ambient) {
                out.push(label("ta"));
            }
        }
        "inclinacion" => {
            if get("inc").is_some_and(|x| x > 10.0) {
                out.push(label("inc"));
            }
        }
        // La Tabla A.1 termina en 0,150 %: un 5 % ya no es un tanque que cambia.
        _ => {
            if recalibration(f, lang).is_ok_and(|x| x.shift.abs() > 5.0) {
                out.push(pick(lang, &SHIFT));
            }
        }
    }
    out
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let mut out = results(f, lang)?;
    out[0]
        .notes
        .splice(0..0, odd_data(f, lang).iter().map(|x| odd(lang, x)));
    Ok(out)
}

fn results(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let r4 = |label: &str, x: f64| row(lang, label, c::round4(x), 4, x, 7);
    match f.get("modo") {
        "circunferencia" => {
            let (x, y) = circumference(f, lang)?;
            let mut rows = vec![r4(pick(lang, &INTERNAL), y.internal)];
            if let Some((_, full)) = y.full {
                rows.push(r4(pick(lang, &FULL), full));
            }
            let mut b = vec![block(
                lang,
                &["Circunferencia", "Circumference", "Circunferência"],
                rows,
            )];
            let mut d = Vec::new();
            if x.tape != 0.0 {
                d.push(r4(
                    pick(lang, &["Por la cinta", "For the tape", "Pela trena"]),
                    x.tape,
                ));
            }
            if x.rise != c::TapeRise::None {
                let raw = c::tape_rise(x.rise, x.diameter.unwrap_or(1.0)).unwrap_or(0.0);
                d.push(row(
                    lang,
                    pick(
                        lang,
                        &[
                            "Por los salientes",
                            "For the projections",
                            "Pelos ressaltos",
                        ],
                    ),
                    y.rise,
                    4,
                    raw,
                    7,
                ));
            }
            if let Some((g, h)) = x.liquid {
                d.push(row(
                    lang,
                    pick(
                        lang,
                        &[
                            "Por el líquido dentro",
                            "For the liquid inside",
                            "Pelo líquido dentro",
                        ],
                    ),
                    y.head,
                    4,
                    c::head_stretch(g, h, y.taped, x.thickness),
                    7,
                ));
            }
            d.push(row(
                lang,
                pick(
                    lang,
                    &[
                        "Por el espesor de la lámina",
                        "For the plate thickness",
                        "Pela espessura da chapa",
                    ],
                ),
                y.plate,
                4,
                std::f64::consts::PI * x.thickness / 6.0,
                7,
            ));
            b.push(block(
                lang,
                &[
                    "Se resta a la medida (ft)",
                    "Deducted from the measure (ft)",
                    "Subtrai-se da medida (ft)",
                ],
                d,
            ));
            Ok(b)
        }
        "anillos" => {
            let (_, _, s) = shell(f, lang)?;
            let per = block(
                lang,
                &[
                    "Volumen por pulgada (bbl/in)",
                    "Volume per inch (bbl/in)",
                    "Volume por polegada (bbl/in)",
                ],
                s.rings
                    .iter()
                    .enumerate()
                    .map(|(i, x)| {
                        let raw = std::f64::consts::PI * x.radius * x.radius / c::IN3_PER_BBL;
                        row(lang, &ring_name(lang, i), x.per_inch, 4, raw, 7)
                    })
                    .collect(),
            );
            let mut out = vec![per];
            if s.rings.len() > 1 {
                out.push(block(
                    lang,
                    &[
                        "Más lo que crecen los de abajo (bbl/in)",
                        "Plus the growth of the rings below (bbl/in)",
                        "Mais o que crescem os de baixo (bbl/in)",
                    ],
                    s.rings
                        .iter()
                        .enumerate()
                        .skip(1)
                        .map(|(i, x)| r4(&ring_name(lang, i), x.below))
                        .collect(),
                ));
            }
            let mut vols: Vec<_> = s
                .rings
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    row(
                        lang,
                        &ring_name(lang, i),
                        api_core::mpms11_5::round_half_up(x.volume, 0.01),
                        2,
                        x.volume,
                        5,
                    )
                })
                .collect();
            vols.push(row(
                lang,
                pick(lang, &["Todos", "All", "Todos"]),
                api_core::mpms11_5::round_half_up(s.volume, 0.01),
                2,
                s.volume,
                5,
            ));
            let mut b = block(
                lang,
                &["Volumen (bbl)", "Volume (bbl)", "Volume (bbl)"],
                vols,
            );
            b.notes.push(
                pick(
                    lang,
                    &[
                        "Solo la lámina: sin accesorios internos, fondo, techo flotante ni inclinación.",
                        "Shell only: no deadwood, bottom, floating roof or tilt.",
                        "Só o costado: sem acessórios internos, fundo, teto flutuante nem inclinação.",
                    ],
                )
                .to_string(),
            );
            out.push(b);
            Ok(out)
        }
        "cinta" => {
            let x = tape(f, lang)?;
            let mut b = block(
                lang,
                &["Cinta de trabajo", "Working tape", "Trena de trabalho"],
                vec![
                    row(
                        lang,
                        pick(
                            lang,
                            &[
                                "Se resta a cada medida (ft)",
                                "Deduct from each measure (ft)",
                                "Subtrai-se de cada medida (ft)",
                            ],
                        ),
                        x.correction,
                        4,
                        need_pos(f, "ct")? - x.master_60,
                        7,
                    ),
                    r4(
                        pick(
                            lang,
                            &[
                                "Maestra, a 60 °F (ft)",
                                "Master tape, at 60 °F (ft)",
                                "Mestra, a 60 °F (ft)",
                            ],
                        ),
                        x.master_60,
                    ),
                ],
            );
            if x.correction < 0.0 {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "Sale negativa: la cinta de trabajo lee de menos y la corrección se suma.",
                            "It is negative: the working tape under-reads and the correction adds.",
                            "Sai negativa: a trena de trabalho lê a menos e a correção se soma.",
                        ],
                    )
                    .to_string(),
                );
            }
            Ok(vec![b])
        }
        "lamina" => {
            let x = shell_temp(f, lang)?;
            let mut rows = vec![row(
                lang,
                pick(
                    lang,
                    &["Volumen corregido", "Corrected volume", "Volume corrigido"],
                ),
                api_core::mpms11_5::round_half_up(x.volume, 0.01),
                2,
                x.volume,
                5,
            )];
            if x.table.is_some() {
                rows.push(row(
                    lang,
                    pick(
                        lang,
                        &["Volumen a 60 °F", "Volume at 60 °F", "Volume a 60 °F"],
                    ),
                    api_core::mpms11_5::round_half_up(x.volume_60, 0.01),
                    2,
                    x.volume_60,
                    5,
                ));
            }
            rows.push(row(
                lang,
                pick(
                    lang,
                    &["Factor de la lámina", "Shell factor", "Fator do costado"],
                ),
                api_core::mpms11_5::round_half_up(x.factor, 1e-8),
                8,
                x.factor,
                10,
            ));
            rows.push(row(
                lang,
                pick(
                    lang,
                    &[
                        "Temperatura de la lámina (°F)",
                        "Shell temperature (°F)",
                        "Temperatura do costado (°F)",
                    ],
                ),
                api_core::mpms11_5::round_half_up(x.ts, 0.01),
                2,
                x.ts,
                4,
            ));
            let mut b = block(lang, &["Lámina", "Tank shell", "Costado"], rows);
            b.notes.push(pick(lang, &SHELL_USE).to_string());
            Ok(vec![b])
        }
        "inclinacion" => {
            let m = need_nonneg(f, "inc")?;
            let x = c::tilt_percent(m).map_err(|_| Problem::Negative("inc"))?;
            let mut b = block(
                lang,
                &["Inclinación", "Tilt", "Inclinação"],
                vec![row(
                    lang,
                    pick(
                        lang,
                        &[
                            "Corrección del volumen (%)",
                            "Volume correction (%)",
                            "Correção do volume (%)",
                        ],
                    ),
                    api_core::mpms11_5::round_half_up(x, 1e-4),
                    4,
                    x,
                    7,
                )],
            );
            b.notes.push(
                pick(
                    lang,
                    if c::tilt_applies(m) {
                        &[
                            "Llega a 1 en 70: la tabla se corrige, y la corrección se suma (§19.8).",
                            "It reaches 1 in 70: the table is corrected, and the correction is added (§19.8).",
                            "Chega a 1 em 70: a tabela é corrigida, e a correção se soma (§19.8).",
                        ]
                    } else {
                        &[
                            "Es menos de 1 en 70: se puede despreciar.",
                            "It is less than 1 in 70: it may be disregarded.",
                            "É menos de 1 em 70: pode ser desprezada.",
                        ]
                    },
                )
                .to_string(),
            );
            Ok(vec![b])
        }
        _ => {
            let x = recalibration(f, lang)?;
            let mut b = block(
                lang,
                &[
                    "Próxima calibración",
                    "Next calibration",
                    "Próxima calibração",
                ],
                vec![
                    plain(
                        pick(lang, &["Intervalo", "Interval", "Intervalo"]),
                        format!("{} {}", x.years, pick(lang, &["años", "years", "anos"])),
                    ),
                    row(lang, pick(lang, &SHIFT), x.shift_reported, 3, x.shift, 6),
                ],
            );
            b.notes.push(
                pick(
                    lang,
                    &[
                        "Se calibra antes si el tanque se abre para inspección, reparación o cambios. En servicio desde el 1 ene 2020, además entre 1 y 5 años después de empezar (A.2.2.1). En servicio desde antes, Clase A y sin aislar, la próxima es en la siguiente inspección API 653 o, si no hay una programada, al cumplirse este intervalo o el 1 ene 2035, lo más tarde (A.2.2.2).",
                        "Calibrate earlier if the tank is opened for inspection, repair or modification. In service since Jan 1, 2020, also between 1 and 5 years after starting (A.2.2.1). In service before that, Class A and not insulated, the next one is at the next API 653 inspection or, if none is scheduled, at the end of this interval or Jan 1, 2035, whichever is later (A.2.2.2).",
                        "Calibra-se antes se o tanque for aberto para inspeção, reparo ou mudanças. Em serviço desde 1 jan 2020, além disso entre 1 e 5 anos depois de começar (A.2.2.1). Em serviço desde antes, Classe A e sem isolamento, a próxima é na inspeção API 653 seguinte ou, se não há uma programada, ao fim deste intervalo ou em 1 jan 2035, o que for mais tarde (A.2.2.2).",
                    ],
                )
                .to_string(),
            );
            if x.years == 5 {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "Con 5 años conviene investigar la causa del cambio (A.2.2).",
                            "With 5 years the cause of the change should be investigated (A.2.2).",
                            "Com 5 anos convém investigar a causa da mudança (A.2.2).",
                        ],
                    )
                    .to_string(),
                );
            }
            if x.shift_reported < 0.0 {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "La tabla nueva da menos volumen. La norma no dice cómo tratar el signo: se usa el valor absoluto.",
                            "The new table gives less volume. The standard does not say how to treat the sign: the absolute value is used.",
                            "A tabela nova dá menos volume. A norma não diz como tratar o sinal: usa-se o valor absoluto.",
                        ],
                    )
                    .to_string(),
                );
            }
            Ok(vec![b])
        }
    }
}

/// Pasos de cada modo, sin ecuaciones: qué se calcula, la sección, los datos y el resultado sin
/// redondear.
fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let sec = |s: &str| localize_cite(lang, s);
    let txt = |k: &str| n(lang, f.get(k).trim());
    let mut out = Vec::new();
    match f.get("modo") {
        "circunferencia" => {
            let (x, y) = circumference(f, lang).ok()?;
            if x.tape != 0.0 {
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Medida con la cinta corregida",
                            "Measure with the tape corrected",
                            "Medida com a trena corrigida",
                        ],
                    ),
                    &sec("MPMS 2.2A §7.3 b) y Anexo B, Tabla B.2"),
                    format!(
                        "C = {}; {} {}",
                        txt("c"),
                        pick(lang, &["cinta", "tape", "trena"]),
                        txt("cinta")
                    ),
                    y.taped,
                    7,
                    "ft",
                ));
            }
            if x.rise != c::TapeRise::None {
                let raw = c::tape_rise(x.rise, x.diameter?).ok()?;
                let mut data = format!("N = {}; t = {}", txt("ns"), txt("es"));
                if f.get("salto") == "platina" {
                    data += &format!("; w = {}", txt("as"));
                }
                data += &format!("; d = {} in", fx(lang, x.diameter?, 2));
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Deducción por los salientes",
                            "Deduction for the projections",
                            "Dedução pelos ressaltos",
                        ],
                    ),
                    &sec(if f.get("salto") == "platina" {
                        "MPMS 2.2A §19.5, Ec. 3"
                    } else {
                        "MPMS 2.2A §19.5, Ec. 5"
                    }),
                    data,
                    raw,
                    7,
                    "ft",
                ));
            }
            if let Some((g, h)) = x.liquid {
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Estiramiento por el líquido al medir",
                            "Stretch by the liquid when strapped",
                            "Estiramento pelo líquido ao medir",
                        ],
                    ),
                    &sec("MPMS 2.2A §19.6, Ec. 6"),
                    format!(
                        "DR = {}; h = {}; C = {}; t = {}",
                        txt("g1"),
                        txt("h1"),
                        fx(lang, y.taped, 4),
                        txt("t")
                    ),
                    c::head_stretch(g, h, y.taped, x.thickness),
                    7,
                    "ft",
                ));
            }
            out.push(step(
                pick(
                    lang,
                    &[
                        "Deducción por el espesor",
                        "Deduction for the thickness",
                        "Dedução pela espessura",
                    ],
                ),
                &sec("MPMS 2.2A §19.4, Ec. 2, y B.1.5"),
                format!("t = {} in", txt("t")),
                std::f64::consts::PI * x.thickness / 6.0,
                7,
                "ft",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Circunferencia interior, sin líquido",
                        "Internal circumference, no liquid",
                        "Circunferência interna, sem líquido",
                    ],
                ),
                &sec("MPMS 2.2A Anexo B.1, Tabla B.2"),
                format!(
                    "{}; {}",
                    fx(lang, y.taped, 4),
                    [y.rise, y.head, y.plate]
                        .iter()
                        .filter(|v| **v != 0.0)
                        .map(|v| format!("− {}", fx(lang, *v, 4)))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                y.internal,
                7,
                "ft",
            ));
            if let (Some((g, h)), Some((_, full))) = (x.service, y.full) {
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Estiramiento con el anillo lleno",
                            "Stretch with the ring full",
                            "Estiramento com o anel cheio",
                        ],
                    ),
                    &sec("MPMS 2.2A Anexo B.1.6"),
                    format!(
                        "DR = {}; h = {}; C = {}; t = {}",
                        txt("g2"),
                        txt("h2"),
                        fx(lang, y.internal, 4),
                        txt("t")
                    ),
                    c::head_stretch(g, h, y.internal, x.thickness),
                    7,
                    "ft",
                ));
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Circunferencia interior con el anillo lleno",
                            "Internal circumference, ring full",
                            "Circunferência interna com o anel cheio",
                        ],
                    ),
                    &sec("MPMS 2.2A Anexo B.1.6"),
                    format!(
                        "{}; + {}",
                        fx(lang, y.internal, 4),
                        fx(lang, full - y.internal, 4)
                    ),
                    full,
                    7,
                    "ft",
                ));
            }
        }
        "anillos" => {
            let (rings, _, s) = shell(f, lang).ok()?;
            out.push(step(
                pick(
                    lang,
                    &[
                        "Diámetro interior medio",
                        "Mean internal diameter",
                        "Diâmetro interno médio",
                    ],
                ),
                &sec("MPMS 2.2A Anexo B.1.8"),
                format!(
                    "{} {}",
                    rings.len(),
                    pick(
                        lang,
                        &["circunferencias", "circumferences", "circunferências"]
                    )
                ),
                s.diameter,
                6,
                "ft",
            ));
            for (i, (r, x)) in rings.iter().zip(&s.rings).enumerate() {
                let name = ring_name(lang, i);
                out.push(step(
                    &format!("{name}, {}", pick(lang, &["radio", "radius", "raio"])),
                    &sec("MPMS 2.2A Anexo B.1.7"),
                    format!("C = {} ft", fx(lang, r.circumference, 4)),
                    x.radius,
                    6,
                    "in",
                ));
                out.push(step(
                    &format!(
                        "{name}, {}",
                        pick(
                            lang,
                            &[
                                "volumen por pulgada",
                                "volume per inch",
                                "volume por polegada"
                            ]
                        )
                    ),
                    &sec("MPMS 2.2A Anexo B.1.7"),
                    format!("r = {} in", fx(lang, x.radius, 4)),
                    std::f64::consts::PI * x.radius * x.radius / c::IN3_PER_BBL,
                    7,
                    "bbl/in",
                ));
                if i + 1 < rings.len() {
                    out.push(step(
                        &format!(
                            "{name}, {}",
                            pick(
                                lang,
                                &[
                                    "crecimiento por pulgada de líquido encima",
                                    "growth per inch of liquid above",
                                    "crescimento por polegada de líquido acima"
                                ]
                            )
                        ),
                        &sec("MPMS 2.2A §19.6, Ec. 7, y B.1.8"),
                        format!(
                            "DR = {}; d = {} ft; h = {} in; t = {} in",
                            txt("g"),
                            fx(lang, s.diameter, 4),
                            n(lang, r.height.to_string()),
                            n(lang, r.thickness.to_string())
                        ),
                        x.growth,
                        4,
                        "bbl/in",
                    ));
                }
                out.push(step(
                    &format!("{name}, {}", pick(lang, &["volumen", "volume", "volume"])),
                    &sec("MPMS 2.2A Anexo B, Tabla B.3A"),
                    format!(
                        "{} + {} bbl/in; h = {} in",
                        fx(lang, x.per_inch, 4),
                        fx(lang, x.below, 4),
                        n(lang, r.height.to_string())
                    ),
                    x.volume,
                    5,
                    "bbl",
                ));
            }
            out.push(step(
                pick(
                    lang,
                    &[
                        "Volumen de los anillos",
                        "Volume of the rings",
                        "Volume dos anéis",
                    ],
                ),
                &sec("MPMS 2.2A Anexo B, Tabla B.3A"),
                format!(
                    "{} {}",
                    rings.len(),
                    pick(lang, &["anillos", "rings", "anéis"])
                ),
                s.volume,
                5,
                "bbl",
            ));
        }
        "cinta" => {
            let x = tape(f, lang).ok()?;
            let tc = num(f, "tc", false).ok()?.unwrap_or(68.0);
            out.push(step(
                pick(
                    lang,
                    &[
                        "Maestra, corregida por su certificado",
                        "Master tape, certificate applied",
                        "Mestra, corrigida pelo certificado",
                    ],
                ),
                &sec("MPMS 2.2A Anexo B.1.1"),
                format!("{} ft; {} / 100 ft", txt("cm"), txt("cert")),
                x.master_certified,
                7,
                "ft",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Factor de temperatura de la maestra",
                        "Master tape temperature factor",
                        "Fator de temperatura da mestra",
                    ],
                ),
                &sec("MPMS 2.2A §19.3, Ec. 1"),
                format!("{} °F → 60 °F", n(lang, tc.to_string())),
                x.factor,
                8,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &["Maestra a 60 °F", "Master tape at 60 °F", "Mestra a 60 °F"],
                ),
                &sec("MPMS 2.2A Anexo B.1.2"),
                format!(
                    "{} × {}",
                    fx(lang, x.master_certified, 4),
                    fx(lang, x.factor, 7)
                ),
                x.master_60,
                7,
                "ft",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Corrección de la cinta de trabajo",
                        "Working tape correction",
                        "Correção da trena de trabalho",
                    ],
                ),
                &sec("MPMS 2.2A Anexo B.1.2"),
                format!("{} − {}", txt("ct"), fx(lang, x.master_60, 4)),
                need_pos(f, "ct").ok()? - x.master_60,
                7,
                "ft",
            ));
        }
        "lamina" => {
            let x = shell_temp(f, lang).ok()?;
            let ambient = if f.get("aislado") == "si" {
                pick(lang, &["aislado", "insulated", "isolado"]).to_string()
            } else {
                format!("Ta = {}", txt("ta"))
            };
            let mut pair = |tl: String, ts: f64, k: f64, of_table: bool| {
                let suffix = if of_table {
                    pick(lang, &[" de la tabla", " of the table", " da tabela"])
                } else {
                    ""
                };
                out.push(step(
                    &format!(
                        "{}{suffix}",
                        pick(
                            lang,
                            &[
                                "Temperatura de la lámina",
                                "Shell temperature",
                                "Temperatura do costado"
                            ]
                        )
                    ),
                    &sec("MPMS 2.2A §19.7, Ec. 9"),
                    format!("TL = {tl}; {ambient}"),
                    ts,
                    4,
                    "°F",
                ));
                out.push(step(
                    &format!(
                        "{}{suffix}",
                        pick(
                            lang,
                            &["Factor de la lámina", "Shell factor", "Fator do costado"]
                        )
                    ),
                    &sec("MPMS 2.2A §19.7, Ec. 8"),
                    format!("TS = {} °F", fx(lang, ts, 2)),
                    k,
                    10,
                    "",
                ));
            };
            if let Some((ts, k)) = x.table {
                pair(txt("tt"), ts, k, true);
            }
            pair(txt("tl"), x.ts, x.factor, false);
            if let Some((_, k)) = x.table {
                out.push(step(
                    pick(
                        lang,
                        &["Volumen a 60 °F", "Volume at 60 °F", "Volume a 60 °F"],
                    ),
                    &sec("MPMS 2.2A Anexo D.3"),
                    format!("{} / {}", txt("v"), fx(lang, k, 8)),
                    x.volume_60,
                    5,
                    "",
                ));
            }
            out.push(step(
                pick(
                    lang,
                    &["Volumen corregido", "Corrected volume", "Volume corrigido"],
                ),
                &sec("MPMS 2.2A Anexo D.3"),
                format!("{} × {}", fx(lang, x.volume_60, 2), fx(lang, x.factor, 8)),
                x.volume,
                5,
                "",
            ));
        }
        "inclinacion" => {
            let x = c::tilt_percent(need_nonneg(f, "inc").ok()?).ok()?;
            out.push(step(
                pick(
                    lang,
                    &[
                        "Corrección por inclinación",
                        "Tilt correction",
                        "Correção por inclinação",
                    ],
                ),
                &sec("MPMS 2.2A §19.8, Ec. 10"),
                format!("{} ft / 100 ft", txt("inc")),
                x,
                7,
                "%",
            ));
        }
        _ => {
            let x = recalibration(f, lang).ok()?;
            let s = sec("MPMS 2.2A Anexo A, A.2.5");
            for (name, a, b, v) in [
                (
                    pick(
                        lang,
                        &[
                            "Volumen entre niveles, tabla anterior",
                            "Volume between levels, previous table",
                            "Volume entre níveis, tabela anterior",
                        ],
                    ),
                    "vh1",
                    "vl1",
                    x.previous,
                ),
                (
                    pick(
                        lang,
                        &[
                            "Volumen entre niveles, tabla nueva",
                            "Volume between levels, new table",
                            "Volume entre níveis, tabela nova",
                        ],
                    ),
                    "vh2",
                    "vl2",
                    x.new,
                ),
            ] {
                out.push(step(name, &s, format!("{} − {}", txt(a), txt(b)), v, 4, ""));
            }
            out.push(step(
                pick(
                    lang,
                    &[
                        "Corrimiento de volumen",
                        "Volume shift",
                        "Deslocamento de volume",
                    ],
                ),
                &s,
                format!("{}; {}", fx(lang, x.previous, 2), fx(lang, x.new, 2)),
                x.shift,
                6,
                "%",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Años, antes de los límites de 5 y 25",
                        "Years, before the 5 and 25 limits",
                        "Anos, antes dos limites de 5 e 25",
                    ],
                ),
                &sec("MPMS 2.2A Anexo A, Tabla A.1"),
                format!("{} %", fx(lang, x.shift_reported.abs(), 3)),
                x.raw_years,
                2,
                "",
            ));
        }
    }
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    let s = match f.get("modo") {
        "circunferencia" => "§19.3 a §19.6 y Anexo B.1",
        "anillos" => "§19.6 y Anexo B.1.7 y B.1.8",
        "cinta" => "§19.3 y Anexo B.1.1 y B.1.2",
        "lamina" => "§19.7 y Anexo D",
        "inclinacion" => "§19.8, Ec. 10",
        _ => "Anexo A, A.2.5 y A.2.6",
    };
    format!("API MPMS 2.2A (2019) {s}")
}

pub static SPEC: Spec = Spec {
    screen: Screen::Strapping,
    title: ["Aforo de tanques", "Tank strapping", "Arqueação de tanques"],
    intro: [
        "Tanques verticales aforados con cinta: cuándo recalibrar y cómo pasar de lo medido por fuera al volumen por pulgada.",
        "Upright tanks calibrated by strapping: when to recalibrate and how to go from outside measurements to volume per inch.",
        "Tanques verticais arqueados com trena: quando recalibrar e como passar do medido por fora ao volume por polegada.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[("modo", "intervalo"), ("salto", "no"), ("aislado", "no")],
    steps,
};

/// Tabla A.2, segundo tanque.
#[cfg(test)]
pub const A2: &str =
    "?pantalla=aforo&modo=intervalo&vl1=14382.68&vh1=187931.69&vl2=15098.44&vh2=188807.28";
/// Tabla B.2, circunferencia B, y B.1.6.
#[cfg(test)]
pub const B: &str = "?pantalla=aforo&modo=circunferencia&c=210.665&t=0.4375&cinta=0.0154&salto=platina&ns=14&es=0.75&as=10&dn=67&g1=1&h1=31.2917&g2=0.7389&h2=7.9583";
/// Anexo B.1.7 y B.1.8: los seis anillos.
#[cfg(test)]
pub const RINGS: &str = "?pantalla=aforo&modo=anillos&g=0.7389&anillos=210.3658%200.5%2095.5%0A210.1874%200.4375%2095.5%0A210.4583%200.3125%2097.5%0A210.4164%200.25%2095.5%0A210.4405%200.25%2095.5%0A210.4347%200.25%2096.5";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::by_labels;

    fn get(b: &[Block], title: &str, u: &str) -> String {
        b.iter()
            .find(|b| b.title == title)
            .and_then(|b| b.rows.iter().find(|r| r.unit == u))
            .unwrap_or_else(|| panic!("{title} / {u}"))
            .rounded
            .clone()
    }

    fn run(q: &str, lang: Lang) -> Vec<Block> {
        let (f, p) = SPEC.parse_query(q);
        assert!(p.is_empty(), "{p:?}");
        compute(&f, lang).unwrap()
    }

    /// Tabla A.2 escrita siguiendo los rótulos de la pantalla.
    #[test]
    fn interval_by_labels() {
        let f = by_labels(
            &SPEC,
            "intervalo",
            &[
                ("anterior, nivel bajo", "14382.68"),
                ("anterior, nivel alto", "187931.69"),
                ("nueva, nivel bajo", "15098.44"),
                ("nueva, nivel alto", "188807.28"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Próxima calibración", "Intervalo"), "15 años");
        assert_eq!(
            get(&b, "Próxima calibración", "Corrimiento de volumen (%)"),
            "0,092"
        );
        let st = steps(&f, Lang::Es).unwrap();
        assert_eq!(st.last().unwrap().value, 30.0 - 16_666.7 * 0.092 / 100.0);
        // El cuarto tanque da 5 años y avisa.
        let b = run(
            "?modo=intervalo&vl1=4887.65&vh1=28104.39&vl2=4876.09&vh2=28130.99",
            Lang::En,
        );
        assert_eq!(get(&b, "Next calibration", "Interval"), "5 years");
        assert_eq!(b[0].notes.len(), 2);
    }

    #[test]
    fn circumference_by_labels() {
        let mut f = SPEC.form();
        f.set("modo", "circunferencia".into());
        f.set("salto", "platina".into());
        for (text, v) in [
            ("Circunferencia medida", "210,665"),
            ("Espesor de la lámina", "0,4375"),
            ("Corrección de la cinta", "0,0154"),
            ("Cuántos por anillo", "14"),
            ("Espesor del saliente", "0,75"),
            ("Ancho de la platina", "10"),
            ("Diámetro nominal", "67"),
            ("DR del líquido al medir", "1"),
            ("Altura sobre la medida", "31,2917"),
            ("DR del líquido de servicio", "0,7389"),
            ("Altura con el anillo lleno", "7,9583"),
        ] {
            let hits: Vec<_> = SPEC
                .visible(&f)
                .into_iter()
                .filter(|x| x.label[0].contains(text))
                .collect();
            assert_eq!(hits.len(), 1, "{text}");
            f.set(hits[0].key, v.into());
        }
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Circunferencia", INTERNAL[0]), "210,2371");
        assert_eq!(get(&b, "Circunferencia", FULL[0]), "210,2540");
        let d = "Se resta a la medida (ft)";
        assert_eq!(get(&b, d, "Por los salientes"), "0,0930");
        assert_eq!(get(&b, d, "Por el líquido dentro"), "0,0904");
        assert_eq!(get(&b, d, "Por el espesor de la lámina"), "0,2291");
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 7);
        // Sin salientes no pide sus datos; con la DR y sin la altura, dice qué falta.
        f.set("salto", "no".into());
        assert!(!SPEC.visible(&f).iter().any(|x| x.key == "dn"));
        assert!(compute(&f, Lang::Es).is_ok());
        f.set("h1", String::new());
        assert_eq!(compute(&f, Lang::Es), Err(Problem::Missing("h1")));
    }

    #[test]
    fn rings_tape_shell_and_tilt() {
        let b = run(RINGS, Lang::Es);
        assert_eq!(
            get(&b, "Volumen por pulgada (bbl/in)", "Anillo 3"),
            "52,3147"
        );
        assert_eq!(
            get(&b, "Más lo que crecen los de abajo (bbl/in)", "Anillo 6"),
            "0,0572"
        );
        assert_eq!(get(&b, "Volumen (bbl)", "Todos"), "30126,52");
        let b = run("?modo=cinta&ct=210.69&cm=210.68&cert=100.0026", Lang::Es);
        assert_eq!(
            get(&b, "Cinta de trabajo", "Se resta a cada medida (ft)"),
            "0,0154"
        );
        let b = run("?modo=lamina&v=100279.8&tl=200&ta=70&tt=300", Lang::En);
        assert_eq!(get(&b, "Tank shell", "Corrected volume"), "100159.58");
        assert_eq!(get(&b, "Tank shell", "Volume at 60 °F"), "100000.00");
        let b = run("?modo=inclinacion&inc=2.0", Lang::Pt);
        assert_eq!(get(&b, "Inclinação", "Correção do volume (%)"), "0,0200");
        // Todos los modos dan pasos, y ninguno habla de otro.
        for q in [
            A2,
            B,
            RINGS,
            "?modo=cinta&ct=210.69&cm=210.68&cert=100.0026",
        ] {
            let (f, _) = SPEC.parse_query(q);
            for lang in [Lang::Es, Lang::En, Lang::Pt] {
                let st = steps(&f, lang).unwrap();
                assert!(st.iter().all(|s| s.section.starts_with("MPMS 2.2A")));
            }
        }
    }

    #[test]
    fn problems() {
        let (f, _) = SPEC.parse_query("?modo=anillos&g=0.8&anillos=210%200.5");
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
        let (f, _) = SPEC.parse_query("?modo=lamina&v=100&tl=90");
        assert_eq!(compute(&f, Lang::Es), Err(Problem::Missing("ta")));
        let (f, _) = SPEC.parse_query("?modo=intervalo&vl1=10&vh1=5&vl2=1&vh2=9");
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
    }

    /// Un dato imposible calcula, pero se señala por su rótulo; los ejemplos de la norma, no.
    #[test]
    fn odd_data_is_named() {
        let odd = |q: &str| {
            run(q, Lang::Es)[0]
                .notes
                .iter()
                .filter(|x| x.contains("parece un error"))
                .count()
        };
        for q in [
            A2,
            B,
            RINGS,
            "?modo=cinta&ct=210.69&cm=210.68&cert=100.0026",
            "?modo=lamina&v=100279.8&tl=200&ta=70&tt=300",
            "?modo=inclinacion&inc=2.6",
        ] {
            assert_eq!(odd(q), 0, "{q}");
        }
        for q in [
            "?modo=lamina&v=1000&tl=-400&ta=70",
            "?modo=lamina&v=1000&tl=90&ta=5000",
            "?modo=circunferencia&c=210&t=0.5&g1=45&h1=20",
            "?modo=intervalo&vl1=0&vh1=1000&vl2=0&vh2=10000",
            "?modo=cinta&ct=210&cm=2.10&cert=100",
            "?modo=anillos&g=0.8&anillos=210%200.5%2095%0A500%200.5%2095",
        ] {
            assert_eq!(odd(q), 1, "{q}");
        }
        // Las platinas se cuentan enteras.
        let (f, _) = SPEC.parse_query(&B.replace("ns=14", "ns=14.5"));
        assert_eq!(compute(&f, Lang::Es), Err(Problem::NotWhole("ns", 0, 999)));
    }

    /// Lo que la norma pide y el número no dice: los tanques de antes de 2020 y el acero.
    #[test]
    fn notes_carry_the_limits_of_the_standard() {
        for (lang, date) in [
            (Lang::Es, "1 ene 2035"),
            (Lang::En, "Jan 1, 2035"),
            (Lang::Pt, "1 jan 2035"),
        ] {
            assert!(run(A2, lang)[0].notes[0].contains(date));
        }
        let b = run("?modo=lamina&v=1000&tl=90&ta=70", Lang::Es);
        assert!(b[0].notes[0].contains("bajo carbono"));
        let (f, _) = SPEC.parse_query(B);
        assert!(steps(&f, Lang::Es).unwrap()[0].section.contains("§7.3"));
    }
}
