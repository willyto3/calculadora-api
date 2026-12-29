//! Pantalla Conciliación (API MPMS 23.1, 2016): pérdida o ganancia de un periodo, porcentajes
//! acumulados, límites de control y recta de tendencia con su correlación.

use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, figures_row, four_figures, fx, lines,
    localize_cite, need_nonneg, need_pos, norm_problem, num, numbers, pick, plain, row, step,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms23_1 as c;

const PERIOD: &[&str] = &["periodo"];
const CUMUL: &[&str] = &["acumulado"];
const LIMITS: &[&str] = &["limites"];
const MF: &[&str] = &["factores"];
const LINE: &[&str] = &["tendencia"];

static FIELDS: [Field; 13] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            (
                "periodo",
                [
                    "Pérdida o ganancia de un periodo",
                    "Loss or gain of a period",
                    "Perda ou ganho de um período",
                ],
            ),
            (
                "acumulado",
                [
                    "Porcentajes acumulados",
                    "Cumulative percentages",
                    "Porcentagens acumuladas",
                ],
            ),
            (
                "limites",
                [
                    "Límites de control del L/G",
                    "L/G control limits",
                    "Limites de controle do L/G",
                ],
            ),
            (
                "factores",
                [
                    "Límites para factores de medidor",
                    "Limits for meter factors",
                    "Limites para fatores do medidor",
                ],
            ),
            (
                "tendencia",
                [
                    "Recta de tendencia y correlación",
                    "Trend line and correlation",
                    "Reta de tendência e correlação",
                ],
            ),
        ],
        &[],
    ),
    // Un periodo.
    Field::num(
        "bi",
        ["Inventario inicial (BI)", "Opening inventory (BI)", "Estoque inicial (BI)"],
        PERIOD,
    ).qty(),
    Field::num("r", ["Recibos (R)", "Receipts (R)", "Recebimentos (R)"], PERIOD).qty(),
    Field::num(
        "ci",
        ["Inventario final (CI)", "Closing inventory (CI)", "Estoque final (CI)"],
        PERIOD,
    ).qty(),
    Field::num("d", ["Entregas (D)", "Deliveries (D)", "Entregas (D)"], PERIOD).qty().hint([
        "Todo en la misma unidad, de volumen o de masa, y a las mismas condiciones (GSV o NSV).",
        "All in the same unit, volume or mass, and at the same conditions (GSV or NSV).",
        "Tudo na mesma unidade, de volume ou de massa, e nas mesmas condições (GSV ou NSV).",
    ]),
    Field::choice(
        "contra",
        ["Porcentaje sobre", "Percentage of", "Porcentagem sobre"],
        &[
            ("recibos", ["Recibos", "Receipts", "Recebimentos"]),
            ("entregas", ["Entregas", "Deliveries", "Entregas"]),
        ],
        PERIOD,
    )
    .narrow(),
    Field::choice(
        "signo",
        ["La pérdida va", "A loss is", "A perda vai"],
        &[
            ("negativa", ["Con signo menos", "Negative", "Com sinal menos"]),
            ("positiva", ["Con signo más", "Positive", "Com sinal mais"]),
        ],
        PERIOD,
    )
    .narrow(),
    // Acumulados.
    Field::area(
        "periodos",
        [
            "Periodos: recibos (o entregas) y L/G por renglón",
            "Periods: receipts (or deliveries) and L/G per line",
            "Períodos: recebimentos (ou entregas) e L/G por linha",
        ],
        CUMUL,
    )
    .qty()
    .hint([
        "En orden y en la misma unidad: si los recibos van en miles de barriles, el L/G también.",
        "In order and in the same unit: if receipts are in thousand barrels, so is L/G.",
        "Em ordem e na mesma unidade: se os recebimentos vão em mil barris, o L/G também.",
    ]),
    // Límites de control.
    Field::area(
        "lg",
        [
            "L/G de cada periodo (%), en orden",
            "L/G of each period (%), in order",
            "L/G de cada período (%), em ordem",
        ],
        LIMITS,
    ),
    Field::area(
        "nuevos",
        [
            "Periodos nuevos para comparar (%, opcional)",
            "New periods to compare (%, optional)",
            "Períodos novos para comparar (%, opcional)",
        ],
        LIMITS,
    )
    .optional()
    .hint([
        "Los límites salen de la historia de arriba; los nuevos solo se comparan con ellos. Deja fuera de la historia los periodos con una falla conocida: debe ser lo normal del sistema (§4.4.6).",
        "The limits come from the history above; the new ones are only compared with them. Leave periods with a known failure out of the history: it must show normal performance (§4.4.6).",
        "Os limites saem do histórico acima; os novos só se comparam com eles. Deixe fora do histórico os períodos com uma falha conhecida: ele deve ser o normal do sistema (§4.4.6).",
    ]),
    Field::area(
        "mf",
        [
            "Factores de medidor, en orden",
            "Meter factors, in order",
            "Fatores do medidor, em ordem",
        ],
        MF,
    )
    .hint([
        "Con menos de 24 pruebas, la desviación se estima con la diferencia entre factores seguidos; con 24 o más, es la desviación estándar.",
        "With fewer than 24 provings, the deviation is estimated from the difference between consecutive factors; with 24 or more, it is the standard deviation.",
        "Com menos de 24 provas, o desvio se estima com a diferença entre fatores seguidos; com 24 ou mais, é o desvio padrão.",
    ]),
    // Tendencia.
    Field::area(
        "xy",
        [
            "Puntos: X e Y por renglón",
            "Points: X and Y per line",
            "Pontos: X e Y por linha",
        ],
        LINE,
    )
    .qty()
    .hint([
        "Por ejemplo, el mes (1, 2, 3…) y el L/G acumulado, o la cantidad del mes y su L/G.",
        "For example, the month (1, 2, 3…) and the cumulative L/G, or the monthly quantity and its L/G.",
        "Por exemplo, o mês (1, 2, 3…) e o L/G acumulado, ou a quantidade do mês e o seu L/G.",
    ]),
    Field::opt(
        "x",
        [
            "Proyectar en X (opcional)",
            "Project at X (optional)",
            "Projetar em X (opcional)",
        ],
        LINE,
    ).signed()
    .qty()
    .wide(),
];

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

fn period(f: &ModForm, lang: Lang) -> Result<c::LossGain, Problem> {
    let p = c::Period {
        opening: need_nonneg(f, "bi")?,
        receipts: need_nonneg(f, "r")?,
        closing: need_nonneg(f, "ci")?,
        deliveries: need_nonneg(f, "d")?,
    };
    let basis = if f.get("contra") == "entregas" {
        need_pos(f, "d")?;
        c::Basis::Deliveries
    } else {
        need_pos(f, "r")?;
        c::Basis::Receipts
    };
    c::loss_gain(p, basis).map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Revisa las cantidades.",
                    "Check the quantities.",
                    "Confira as quantidades.",
                ],
            ),
        )
    })
}

/// Renglones de dos números.
fn pairs(f: &ModForm, lang: Lang, key: &'static str) -> Result<Vec<(f64, f64)>, Problem> {
    let l = lines(f.get(key))?;
    if l.is_empty() {
        return Err(Problem::Missing(key));
    }
    if l.iter().any(|x| x.len() != 2) {
        return Err(bad(
            lang,
            [
                "Cada renglón lleva dos números.",
                "Each line takes two numbers.",
                "Cada linha leva dois números.",
            ],
        ));
    }
    Ok(l.iter().map(|x| (x[0], x[1])).collect())
}

fn cumulative(f: &ModForm, lang: Lang) -> Result<Vec<c::Cumulative>, Problem> {
    c::cumulative(&pairs(f, lang, "periodos")?).map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "La cantidad de cada periodo debe ser mayor que cero.",
                    "The quantity of each period must be greater than zero.",
                    "A quantidade de cada período deve ser maior que zero.",
                ],
            ),
        )
    })
}

/// Límites, con la serie que se compara (la historia y los periodos nuevos).
fn limits(f: &ModForm, lang: Lang) -> Result<(c::Limits, Vec<f64>, usize), Problem> {
    let mf = f.get("modo") == "factores";
    let key = if mf { "mf" } else { "lg" };
    let mut series = numbers(f.get(key))?;
    if series.is_empty() {
        return Err(Problem::Missing(key));
    }
    let count = series.len();
    let l = if mf {
        c::meter_factor_limits(&series)
    } else {
        c::control_limits(&series)
    }
    .map_err(|e| {
        let text = if mf {
            [
                "Hacen falta dos factores o más, todos mayores que cero.",
                "Two or more factors are needed, all greater than zero.",
                "São necessários dois fatores ou mais, todos maiores que zero.",
            ]
        } else {
            [
                "Hacen falta dos periodos o más.",
                "Two or more periods are needed.",
                "São necessários dois períodos ou mais.",
            ]
        };
        norm_problem(lang, &e, pick(lang, &text))
    })?;
    if !mf {
        series.extend(numbers(f.get("nuevos"))?);
    }
    Ok((l, series, count))
}

fn line(f: &ModForm, lang: Lang) -> Result<c::Line, Problem> {
    c::least_squares(&pairs(f, lang, "xy")?).map_err(|e| {
        norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Hacen falta dos puntos o más, con X distintas.",
                    "Two or more points with different X are needed.",
                    "São necessários dois pontos ou mais, com X diferentes.",
                ],
            ),
        )
    })
}

/// Decimales con que se escribieron las Y de la recta: el corte y la proyección se dan con uno
/// más, para que un factor de medidor de cuatro decimales no quede en 1,000 (criterio nuestro).
fn y_decimals(f: &ModForm) -> usize {
    f.get("xy")
        .lines()
        .filter_map(|l| {
            let y = l
                .split(|c: char| c.is_whitespace() || c == ';')
                .filter(|t| !t.is_empty())
                .nth(1)?;
            Some(y.rfind([',', '.']).map_or(0, |i| y.len() - i - 1))
        })
        .max()
        .unwrap_or(0)
        .min(9)
}

/// Las señales de pérdida de control, en palabras. `history` son los puntos de la historia: los
/// que siguen son los periodos nuevos y llevan también su propio número, «6 (nuevo 1)».
fn signal_text(lang: Lang, s: c::Signal, history: usize) -> String {
    let point = |i: usize| {
        if i < history {
            (i + 1).to_string()
        } else {
            let word = pick(lang, &["nuevo", "new", "novo"]);
            format!("{} ({word} {})", i + 1, i + 1 - history)
        }
    };
    match s {
        c::Signal::Outside(i) => match lang {
            Lang::Es => format!("El punto {} está fuera de los límites (§4.5.13).", point(i)),
            Lang::En => format!("Point {} is outside the limits (§4.5.13).", point(i)),
            Lang::Pt => format!("O ponto {} está fora dos limites (§4.5.13).", point(i)),
        },
        c::Signal::SameSide { from, to, above } => {
            let (a, b) = (point(from), point(to));
            match (lang, above) {
                (Lang::Es, true) => {
                    format!("Los puntos {a} a {b} van seguidos por encima de la media (§4.5.7).")
                }
                (Lang::Es, false) => {
                    format!("Los puntos {a} a {b} van seguidos por debajo de la media (§4.5.7).")
                }
                (Lang::En, true) => format!("Points {a} to {b} run above the mean (§4.5.7)."),
                (Lang::En, false) => format!("Points {a} to {b} run below the mean (§4.5.7)."),
                (Lang::Pt, true) => format!("Os pontos {a} a {b} seguem acima da média (§4.5.7)."),
                (Lang::Pt, false) => {
                    format!("Os pontos {a} a {b} seguem abaixo da média (§4.5.7).")
                }
            }
        }
        c::Signal::Trend { from, to, up } => {
            let (a, b) = (point(from), point(to));
            match (lang, up) {
                (Lang::Es, true) => format!("Los puntos {a} a {b} suben sin parar (§4.5.7)."),
                (Lang::Es, false) => format!("Los puntos {a} a {b} bajan sin parar (§4.5.7)."),
                (Lang::En, true) => format!("Points {a} to {b} keep rising (§4.5.7)."),
                (Lang::En, false) => format!("Points {a} to {b} keep falling (§4.5.7)."),
                (Lang::Pt, true) => format!("Os pontos {a} a {b} sobem sem parar (§4.5.7)."),
                (Lang::Pt, false) => format!("Os pontos {a} a {b} descem sem parar (§4.5.7)."),
            }
        }
    }
}

const LG: T3 = ["Pérdida o ganancia", "Loss or gain", "Perda ou ganho"];
const QUANTITY: T3 = ["Cantidad", "Quantity", "Quantidade"];
const UPPER: T3 = ["Límite superior", "Upper limit", "Limite superior"];
const LOWER: T3 = ["Límite inferior", "Lower limit", "Limite inferior"];
const MEAN: T3 = ["Media", "Mean", "Média"];
const CONTROL: T3 = [
    "Límites de control",
    "Control limits",
    "Limites de controle",
];
const SLOPE: T3 = ["Pendiente (b)", "Slope (b)", "Inclinação (b)"];
const INTERCEPT: T3 = [
    "Corte con el eje Y (a)",
    "Y intercept (a)",
    "Corte com o eixo Y (a)",
];
const CORREL: T3 = [
    "Coeficiente de correlación",
    "Correlation coefficient",
    "Coeficiente de correlação",
];

fn period_name(lang: Lang, i: usize) -> String {
    format!(
        "{} {}",
        pick(lang, &["Periodo", "Period", "Período"]),
        i + 1
    )
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    match f.get("modo") {
        "acumulado" => {
            let x = cumulative(f, lang)?;
            let col = |title: T3, v: fn(&c::Cumulative) -> f64| {
                block(
                    lang,
                    &title,
                    x.iter()
                        .enumerate()
                        .map(|(i, q)| row(lang, &period_name(lang, i), r(v(q), 1e-3), 3, v(q), 6))
                        .collect(),
                )
            };
            let last = x[x.len() - 1];
            Ok(vec![
                block(
                    lang,
                    &[
                        "Al último periodo",
                        "At the last period",
                        "No último período",
                    ],
                    vec![
                        row(
                            lang,
                            p([
                                "Suma acumulada (%)",
                                "Cumulative sum (%)",
                                "Soma acumulada (%)",
                            ]),
                            r(last.sum, 1e-3),
                            3,
                            last.sum,
                            6,
                        ),
                        row(
                            lang,
                            p(["Suma móvil (%)", "Moving sum (%)", "Soma móvel (%)"]),
                            r(last.moving, 1e-3),
                            3,
                            last.moving,
                            6,
                        ),
                    ],
                ),
                col(
                    [
                        "L/G del periodo (%)",
                        "L/G of the period (%)",
                        "L/G do período (%)",
                    ],
                    |q| q.percent,
                ),
                col(
                    [
                        "Suma acumulada, periodo a periodo (%)",
                        "Cumulative sum, period by period (%)",
                        "Soma acumulada, período a período (%)",
                    ],
                    |q| q.sum,
                ),
                col(
                    [
                        "Suma móvil, periodo a periodo (%)",
                        "Moving sum, period by period (%)",
                        "Soma móvel, período a período (%)",
                    ],
                    |q| q.moving,
                ),
            ])
        }
        "limites" | "factores" => {
            let (l, series, count) = limits(f, lang)?;
            let mf = f.get("modo") == "factores";
            let (d, inc) = if mf { (5, 1e-5) } else { (3, 1e-3) };
            let raw = |t: &T3, x: f64, raw: f64| row(lang, pick(lang, t), r(x, inc), d, raw, d + 3);
            let one = |t: &T3, x: f64| raw(t, x, x);
            // Con rangos, la media, el rango y la desviación ya vienen redondeados (Tabla A.2).
            let (mean, range, sigma) = l
                .range
                .and_then(|_| c::moving_range_unrounded(&series).ok())
                .unwrap_or((l.mean, 0.0, l.sigma));
            let mut rows = vec![
                one(&UPPER, l.upper),
                raw(&MEAN, l.mean, mean),
                one(&LOWER, l.lower),
            ];
            if let Some(ra) = l.range {
                rows.push(raw(
                    &["Rango promedio", "Average range", "Amplitude média"],
                    ra,
                    range,
                ));
                rows.push(raw(
                    &[
                        "Desviación estimada",
                        "Estimated deviation",
                        "Desvio estimado",
                    ],
                    l.sigma,
                    sigma,
                ));
            } else {
                rows.push(one(
                    &["Desviación estándar", "Standard deviation", "Desvio padrão"],
                    l.sigma,
                ));
            }
            rows.push(plain(
                p(["Datos usados", "Data used", "Dados usados"]),
                count.to_string(),
            ));
            let title = if mf {
                p(CONTROL).to_string()
            } else {
                format!("{} (%)", p(CONTROL))
            };
            let mut b = Block {
                title,
                rows,
                notes: Vec::new(),
            };
            let signals = l.signals(&series);
            b.notes
                .extend(signals.iter().map(|s| signal_text(lang, *s, count)));
            if signals.is_empty() {
                b.notes.push(
                    p([
                        "Ningún punto fuera de los límites, ni cinco seguidos de un lado o en una dirección.",
                        "No point outside the limits, nor five in a row on one side or in one direction.",
                        "Nenhum ponto fora dos limites, nem cinco seguidos de um lado ou em uma direção.",
                    ])
                    .to_string(),
                );
            }
            Ok(vec![
                b.with_note_if(
                    !mf && count < c::PRACTICAL_POINTS,
                    p([
                        "Con menos de 24 periodos los límites son provisionales (§4.5.2; en rigor pide 30).",
                        "With fewer than 24 periods the limits are provisional (§4.5.2; strictly it asks for 30).",
                        "Com menos de 24 períodos os limites são provisórios (§4.5.2; a rigor pede 30).",
                    ]),
                )
                .with_note_if(
                    l.range.is_some_and(|x| x == r(x, 1e-5)),
                    p([
                        "Los límites salen con la media, el rango y la desviación ya redondeados, como la Tabla A.2.",
                        "The limits use the mean, range and deviation already rounded, as in Table A.2.",
                        "Os limites usam a média, a amplitude e o desvio já arredondados, como a Tabela A.2.",
                    ]),
                ),
            ])
        }
        "tendencia" => {
            let x = line(f, lang)?;
            let like_y = |label: &str, v: f64| {
                let d = four_figures(v).max(y_decimals(f) + 1);
                row(lang, label, r(v, 10f64.powi(-(d as i32))), d, v, d + 4)
            };
            let mut rows = vec![
                figures_row(lang, p(SLOPE), x.slope),
                like_y(p(INTERCEPT), x.intercept),
            ];
            if let Some(at) = num(f, "x", false)? {
                rows.push(like_y(
                    &format!(
                        "Y {} X = {}",
                        p(["en", "at", "em"]),
                        n(lang, f.get("x").trim())
                    ),
                    x.at(at),
                ));
            }
            let mut out = vec![block(
                lang,
                &["Recta de tendencia", "Trend line", "Reta de tendência"],
                rows,
            )];
            if let Some(k) = x.correlation {
                let mut b = block(
                    lang,
                    &[
                        "Correlación entre X e Y",
                        "Correlation of X and Y",
                        "Correlação entre X e Y",
                    ],
                    vec![row(lang, p(CORREL), r(k, 0.01), 2, k, 5)],
                );
                b.notes.push(
                    p([
                        "Va de −1 a +1: cerca de los extremos es fuerte y cerca de 0, débil o ninguna.",
                        "It goes from −1 to +1: strong near the ends and weak or none near 0.",
                        "Vai de −1 a +1: perto dos extremos é forte e perto de 0, fraca ou nenhuma.",
                    ])
                    .to_string(),
                );
                out.push(b);
            }
            Ok(out)
        }
        _ => {
            let x = period(f, lang)?;
            let k = if f.get("signo") == "positiva" {
                -1.0
            } else {
                1.0
            };
            let (q, pc) = (k * x.quantity + 0.0, k * x.percent + 0.0);
            // Holgura para el error de representación de la resta.
            let zero = x.quantity.abs() <= 1e-12 * (x.available + x.accounted);
            let kind = if zero {
                [
                    "Ni pérdida ni ganancia",
                    "No loss or gain",
                    "Nem perda nem ganho",
                ]
            } else if x.quantity < 0.0 {
                ["Pérdida", "Loss", "Perda"]
            } else {
                ["Ganancia", "Gain", "Ganho"]
            };
            Ok(vec![block(
                lang,
                &LG,
                vec![
                    plain(
                        p(["El sistema tuvo", "The system had", "O sistema teve"]),
                        p(kind).to_string(),
                    ),
                    if zero || q.abs() >= 1.0 {
                        row(lang, p(QUANTITY), r(q, 0.01), 2, q, 5)
                    } else {
                        figures_row(lang, p(QUANTITY), q)
                    },
                    row(
                        lang,
                        if f.get("contra") == "entregas" {
                            p(["% de las entregas", "% of deliveries", "% das entregas"])
                        } else {
                            p(["% de los recibos", "% of receipts", "% dos recebimentos"])
                        },
                        r(pc, 1e-3),
                        3,
                        pc,
                        // Un porcentaje muy pequeño no se queda en 0,000000.
                        four_figures(pc).max(6),
                    ),
                ],
            )])
        }
    }
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let sec = |s: &str| localize_cite(lang, s);
    let txt = |k: &str| n(lang, f.get(k).trim());
    let mut out = Vec::new();
    match f.get("modo") {
        "acumulado" => {
            let x = cumulative(f, lang).ok()?;
            let last = x[x.len() - 1];
            let all = x.iter().map(|q| fx(lang, q.percent, 3)).collect::<Vec<_>>();
            out.push(step(
                p([
                    "Suma acumulada de los L/G en %",
                    "Cumulative sum of the L/G in %",
                    "Soma acumulada dos L/G em %",
                ]),
                &sec("MPMS 23.1 §4.10.2"),
                all.join("; "),
                last.sum,
                6,
                "%",
            ));
            out.push(step(
                p([
                    "Suma móvil: L/G acumulado sobre cantidad acumulada",
                    "Moving sum: cumulative L/G over cumulative quantity",
                    "Soma móvel: L/G acumulado sobre quantidade acumulada",
                ]),
                &sec("MPMS 23.1 §4.10.3"),
                format!(
                    "{}; {}",
                    fx(lang, last.loss_gain, 3),
                    fx(lang, last.throughput, 3)
                ),
                last.moving,
                6,
                "%",
            ));
        }
        "limites" | "factores" => {
            let (l, _, count) = limits(f, lang).ok()?;
            let ranges = l.range.is_some();
            let (d, u) = match (f.get("modo") == "factores", l.range) {
                // Un rango que a 5 decimales sería cero va sin redondear: se ve con 8.
                (true, Some(x)) if x != r(x, 1e-5) => (8, ""),
                (true, _) => (5, ""),
                _ => (6, "%"),
            };
            out.push(step(
                p(["Media de los datos", "Mean of the data", "Média dos dados"]),
                &sec("MPMS 23.1 Anexo A, Ec. A.1"),
                format!("n = {count}"),
                l.mean,
                d,
                u,
            ));
            if let Some(ra) = l.range {
                out.push(step(
                    p([
                        "Promedio de los rangos entre factores seguidos",
                        "Average of the ranges between consecutive factors",
                        "Média das amplitudes entre fatores seguidos",
                    ]),
                    &sec("MPMS 23.1 Anexo A, A.1.2.1"),
                    format!("{} {}", count - 1, p(["rangos", "ranges", "amplitudes"])),
                    ra,
                    d,
                    u,
                ));
            }
            out.push(step(
                if ranges {
                    p([
                        "Desviación estimada con los rangos",
                        "Deviation estimated from the ranges",
                        "Desvio estimado com as amplitudes",
                    ])
                } else {
                    p([
                        "Desviación estándar, con n en el denominador",
                        "Standard deviation, with n in the denominator",
                        "Desvio padrão, com n no denominador",
                    ])
                },
                &sec(if ranges {
                    "MPMS 23.1 Anexo A, Ec. A.4"
                } else {
                    "MPMS 23.1 Anexo A, Ec. A.2"
                }),
                format!("n = {count}"),
                l.sigma,
                d,
                u,
            ));
            for (t, x) in [(UPPER, l.upper), (LOWER, l.lower)] {
                out.push(step(
                    p(t),
                    &sec(if ranges {
                        "MPMS 23.1 Anexo A, Ec. A.3"
                    } else {
                        "MPMS 23.1 §4.4.5"
                    }),
                    format!("{}; {}", fx(lang, l.mean, d), fx(lang, l.sigma, d)),
                    x,
                    d,
                    u,
                ));
            }
        }
        "tendencia" => {
            let x = line(f, lang).ok()?;
            let dy = y_decimals(f) + 1;
            let means = format!(
                "{}; {}",
                fx(lang, x.mean_x, 4),
                fx(lang, x.mean_y, dy.max(4))
            );
            for (t, s, v) in [
                (
                    ["Media de X", "Mean of X", "Média de X"],
                    "MPMS 23.1 Anexo A, A.2",
                    x.mean_x,
                ),
                (
                    ["Media de Y", "Mean of Y", "Média de Y"],
                    "MPMS 23.1 Anexo A, A.2",
                    x.mean_y,
                ),
                (SLOPE, "MPMS 23.1 Anexo A, A.2", x.slope),
                (INTERCEPT, "MPMS 23.1 Anexo A, A.2", x.intercept),
            ] {
                out.push(step(
                    p(t),
                    &sec(s),
                    means.clone(),
                    v,
                    four_figures(v).max(dy) + 4,
                    "",
                ));
            }
            if let Some(k) = x.correlation {
                out.push(step(
                    p(CORREL),
                    &sec("MPMS 23.1 Anexo A, A.1.2.2"),
                    means,
                    k,
                    5,
                    "",
                ));
            }
            if let Ok(Some(at)) = num(f, "x", false) {
                let y = x.at(at);
                out.push(step(
                    p(["Valor de la recta", "Value on the line", "Valor da reta"]),
                    &sec("MPMS 23.1 Anexo A, A.2"),
                    format!("X = {}", txt("x")),
                    y,
                    four_figures(y).max(dy) + 4,
                    "",
                ));
            }
        }
        _ => {
            let x = period(f, lang).ok()?;
            let positive = f.get("signo") == "positiva";
            let k = if positive { -1.0 } else { 1.0 };
            let s = sec("MPMS 23.1 §4.2");
            out.push(step(
                p([
                    "Inventario inicial y recibos",
                    "Opening inventory and receipts",
                    "Estoque inicial e recebimentos",
                ]),
                &s,
                format!("BI = {}; R = {}", txt("bi"), txt("r")),
                x.available,
                3,
                "",
            ));
            out.push(step(
                p([
                    "Inventario final y entregas",
                    "Closing inventory and deliveries",
                    "Estoque final e entregas",
                ]),
                &s,
                format!("CI = {}; D = {}", txt("ci"), txt("d")),
                x.accounted,
                3,
                "",
            ));
            out.push(step(
                p(LG),
                &sec(if positive {
                    "MPMS 23.1 §4.2, Ec. 2"
                } else {
                    "MPMS 23.1 §4.2, Ec. 1"
                }),
                format!("{}; {}", fx(lang, x.accounted, 3), fx(lang, x.available, 3)),
                k * x.quantity + 0.0,
                3,
                "",
            ));
            out.push(step(
                p(["En porcentaje", "As a percentage", "Em porcentagem"]),
                &sec("MPMS 23.1 §4.2.2"),
                if f.get("contra") == "entregas" {
                    format!("D = {}", txt("d"))
                } else {
                    format!("R = {}", txt("r"))
                },
                k * x.percent + 0.0,
                four_figures(x.percent).max(6),
                "%",
            ));
        }
    }
    Some(out)
}

/// 24 factores de medidor o más: ya no se estima la desviación con los rangos (A.1.2.1).
fn many_factors(f: &ModForm) -> bool {
    numbers(f.get("mf")).is_ok_and(|x| x.len() >= c::PRACTICAL_POINTS)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    let s = match f.get("modo") {
        "acumulado" => "§4.10",
        "limites" => "§4.4.5, §4.5 y Anexo A, A.1.1",
        "factores" if many_factors(f) => "§4.6.3 y Anexo A, A.1.1",
        "factores" => "§4.6.4 y Anexo A, A.1.2.1",
        "tendencia" => "Anexo A, A.1.2.2 y A.2",
        _ => "§4.2, Ec. 1 y 2",
    };
    format!("API MPMS 23.1 (2016) {s}")
}

pub static SPEC: Spec = Spec {
    screen: Screen::Recon,
    title: [
        "Conciliación de oleoductos",
        "Pipeline reconciliation",
        "Conciliação de oleodutos",
    ],
    intro: [
        "Cuánto ganó o perdió un sistema, cómo se acumula y cuándo se sale de lo normal. L/G es pérdida o ganancia (loss/gain).",
        "How much a system gained or lost, how it builds up and when it leaves its normal range. L/G is loss/gain.",
        "Quanto um sistema ganhou ou perdeu, como se acumula e quando sai do normal. L/G é perda ou ganho (loss/gain).",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "periodo"),
        ("contra", "recibos"),
        ("signo", "negativa"),
    ],
    steps,
};

/// Tablas 1 y 2 (§4.10), con recibos y L/G en miles de barriles.
#[cfg(test)]
pub const T12: &str = "?pantalla=conciliacion&modo=acumulado&periodos=100%200.100%0A120%200.150%0A110%200.120%0A100%200.110";
/// Tabla A.1.
#[cfg(test)]
pub const A1: &str = "?pantalla=conciliacion&modo=limites&lg=0.12%0A0.15%0A0.11%0A0.08%0A0.13";
/// Tabla A.2.
#[cfg(test)]
pub const A2: &str =
    "?pantalla=conciliacion&modo=factores&mf=1.0005%201.0011%201.0009%201.0006%201.0012";
/// Recta de A.2, proyectada al mes 7.
#[cfg(test)]
pub const LINE_A2: &str = "?pantalla=conciliacion&modo=tendencia&xy=1%20-20%0A2%20-60%0A3%20-140%0A4%20-200%0A5%20-280%0A6%20-320&x=7";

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

    #[test]
    fn period_by_labels() {
        let mut f = by_labels(
            &SPEC,
            "periodo",
            &[
                ("Inventario inicial", "1000"),
                ("Recibos (R)", "500"),
                ("Inventario final", "900"),
                ("Entregas (D)", "590"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, LG[0], "El sistema tuvo"), "Pérdida");
        assert_eq!(get(&b, LG[0], "Cantidad"), "-10,00");
        assert_eq!(get(&b, LG[0], "% de los recibos"), "-2,000");
        f.set("signo", "positiva".into());
        f.set("contra", "entregas".into());
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, LG[1], "Quantity"), "10.00");
        assert_eq!(get(&b, LG[1], "% of deliveries"), "1.695");
        assert_eq!(get(&b, LG[1], "The system had"), "Loss");
        assert_eq!(steps(&f, Lang::Es).unwrap().last().unwrap().digits, 6);
        f.set("d", "0".into());
        assert_eq!(compute(&f, Lang::Es), Err(Problem::NotPositive("d")));
    }

    #[test]
    fn tables_1_and_2() {
        let b = run(T12, Lang::Es);
        let col = |i: usize| {
            b[i].rows
                .iter()
                .map(|r| r.rounded.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(col(1), ["0,100", "0,125", "0,109", "0,110"]);
        assert_eq!(col(2), ["0,100", "0,225", "0,334", "0,444"]);
        assert_eq!(col(3), ["0,100", "0,114", "0,112", "0,112"]);
        assert_eq!(col(0), ["0,444", "0,112"]);
    }

    #[test]
    fn control_limits() {
        let b = run(A1, Lang::Es);
        let t = "Límites de control (%)";
        assert_eq!(get(&b, t, "Media"), "0,118");
        assert_eq!(get(&b, t, "Desviación estándar"), "0,023");
        // Sin señales, y avisa que son pocos datos.
        assert_eq!(b[0].notes.len(), 2);
        // Un periodo nuevo no cambia los límites, solo se compara.
        let c = run(&format!("{A1}&nuevos=0.30"), Lang::Es);
        assert_eq!(b[0].rows, c[0].rows);
        assert!(c[0].notes[0].starts_with("El punto 6 (nuevo 1) está fuera"));
        let b = run(A2, Lang::Es);
        assert_eq!(get(&b, CONTROL[0], UPPER[0]), "1,00200");
        assert_eq!(get(&b, CONTROL[0], LOWER[0]), "0,99972");
        assert_eq!(get(&b, CONTROL[0], "Rango promedio"), "0,00043");
        assert_eq!(get(&b, CONTROL[0], "Desviación estimada"), "0,00038");
    }

    #[test]
    fn small_scales() {
        // En millones de barriles la cantidad es pequeña, no cero.
        let b = run("?bi=0&r=1&ci=0&d=0.996", Lang::Es);
        assert_eq!(get(&b, LG[0], "El sistema tuvo"), "Pérdida");
        assert_eq!(get(&b, LG[0], "Cantidad"), "-0,004000");
        assert_eq!(get(&b, LG[0], "% de los recibos"), "-0,400");
        let b = run("?bi=0.1&r=0.2&ci=0.3&d=0", Lang::Es);
        assert_eq!(get(&b, LG[0], "El sistema tuvo"), "Ni pérdida ni ganancia");
        // Barriles del mes contra L/G en %: la pendiente es muy pequeña.
        let b = run(
            "?modo=tendencia&xy=2000000%200.05%0A2500000%200.061%0A3000000%200.07",
            Lang::Es,
        );
        assert_eq!(get(&b, "Recta de tendencia", SLOPE[0]), "0,00000002000");
        // Una recta que pasa por cero no muestra el error de representación.
        let b = run("?modo=tendencia&xy=1%200.1%0A2%200.2%0A3%200.3", Lang::Es);
        assert_eq!(get(&b, "Recta de tendencia", INTERCEPT[0]), "0,00");
    }

    #[test]
    fn trend_and_correlation() {
        let b = run(LINE_A2, Lang::Es);
        assert_eq!(get(&b, "Recta de tendencia", SLOPE[0]), "-63,43");
        assert_eq!(get(&b, "Recta de tendencia", INTERCEPT[0]), "52,00");
        assert_eq!(get(&b, "Recta de tendencia", "Y en X = 7"), "-392,0");
        let b = run(
            "?modo=tendencia&xy=25300%20-755%0A45300%20-445%0A25200%20-141%0A117050%20-142%0A95000%20-24%0A104600%20-166%0A323200%20250",
            Lang::En,
        );
        assert_eq!(get(&b, "Correlation of X and Y", CORREL[1]), "0.77");
    }

    #[test]
    fn steps_in_every_mode_and_problems() {
        for q in [T12, A1, A2, LINE_A2] {
            let (f, _) = SPEC.parse_query(q);
            for lang in [Lang::Es, Lang::En, Lang::Pt] {
                let st = steps(&f, lang).unwrap();
                assert!(st.len() >= 2 && st.iter().all(|s| s.section.starts_with("MPMS 23.1")));
            }
        }
        for q in [
            "?modo=limites&lg=0.1",
            "?modo=factores&mf=1.0",
            "?modo=tendencia&xy=1%202%0A1%203",
            "?modo=acumulado&periodos=0%201",
            "?modo=acumulado&periodos=1",
        ] {
            let (f, _) = SPEC.parse_query(q);
            assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))), "{q}");
            assert_eq!(steps(&f, Lang::Es), None);
        }
    }

    /// Punto de miles en los renglones: se lee como decimal, pero se dice, como en un periodo.
    #[test]
    fn thousands_separator_in_lines_is_flagged() {
        for (key, typed, read) in [
            (
                "periodos",
                "100.000 100\n120.000 150",
                "«100.000»: Se lee como 100,",
            ),
            (
                "xy",
                "25.300 -755\n45.300 -445",
                "«25.300»: Se lee como 25,3,",
            ),
            ("x", "50.000", "Se lee como 50,"),
        ] {
            let field = FIELDS.iter().find(|x| x.key == key).unwrap();
            assert!(field.qty, "{key}");
            let hint = crate::i18n::qty_hint_any(Lang::Es, typed).unwrap();
            assert!(hint.starts_with(read), "{hint}");
        }
        // Los ejemplos de la norma no avisan.
        for typed in ["100 0.100\n120 0.150", "1 -20\n2 -60"] {
            assert_eq!(crate::i18n::qty_hint_any(Lang::Es, typed), None);
        }
    }

    /// El corte y la proyección llevan un decimal más que las Y: con factores de medidor, cuatro
    /// cifras los dejaban en 1,000 y 1,002.
    #[test]
    fn trend_of_meter_factors_keeps_its_decimals() {
        let q =
            "?modo=tendencia&xy=1%201.0005%0A2%201.0007%0A3%201.0008%0A4%201.0011%0A5%201.0012&x=7";
        let b = run(q, Lang::Es);
        assert_eq!(get(&b, "Recta de tendencia", INTERCEPT[0]), "1,00032");
        assert_eq!(get(&b, "Recta de tendencia", "Y en X = 7"), "1,00158");
        let (f, _) = SPEC.parse_query(q);
        let st = steps(&f, Lang::Es).unwrap();
        assert!(st.last().unwrap().digits >= 5);
        assert!(st[0].data.contains("1,00086"), "{}", st[0].data);
    }

    /// Con 24 factores o más, media y desviación estándar (A.1 y A.2) a 5 decimales y sin %.
    #[test]
    fn many_meter_factors_use_the_standard_deviation() {
        let mf: Vec<String> = (0..25)
            .map(|i| format!("{:.4}", 1.0005 + f64::from(i % 5) * 2e-4))
            .collect();
        let q = format!("?modo=factores&mf={}", mf.join("%20"));
        let b = run(&q, Lang::Es);
        // Media 1,0009 y desviación √8·10⁻⁴ = 0,00028; límites a tres desviaciones.
        assert_eq!(b[0].title, CONTROL[0]);
        assert_eq!(get(&b, CONTROL[0], "Media"), "1,00090");
        assert_eq!(get(&b, CONTROL[0], "Desviación estándar"), "0,00028");
        assert_eq!(get(&b, CONTROL[0], UPPER[0]), "1,00175");
        assert_eq!(get(&b, CONTROL[0], LOWER[0]), "1,00005");
        assert!(b[0].rows.iter().all(|r| r.unit != "Rango promedio"));
        let (f, _) = SPEC.parse_query(&q);
        let st = steps(&f, Lang::Es).unwrap();
        assert!(st.iter().all(|s| s.unit.is_empty() && s.digits == 5));
        assert!(st.iter().any(|s| s.section.contains("Ec. A.2")));
        assert!(cite(&f, Lang::Es).contains("A.1.1"));
        let (f, _) = SPEC.parse_query(A2);
        assert!(cite(&f, Lang::Es).contains("A.1.2.1"));
    }

    /// «Sin redondear» muestra el rango promedio de verdad (0,000425), no el ya redondeado.
    #[test]
    fn unrounded_column_of_meter_factors() {
        let b = run(A2, Lang::Es);
        let raw = |u: &str| {
            let r = b[0].rows.iter().find(|r| r.unit == u).unwrap();
            r.raw.clone()
        };
        assert_eq!(raw("Rango promedio"), "0,00042500");
        assert_eq!(raw("Desviación estimada"), "0,00037677");
        assert_eq!(raw(LOWER[0]), "0,99972000");
        assert!(b[0].notes.iter().any(|n| n.contains("Tabla A.2")));
    }

    #[test]
    fn very_small_loss_is_not_minus_zero() {
        let b = run("?bi=0&r=1000000&ci=0&d=999999.999", Lang::Es);
        let row = &b[0].rows[2];
        assert_eq!(row.rounded, "0,000");
        assert_eq!(row.raw, "-0,0000001000");
    }
}
