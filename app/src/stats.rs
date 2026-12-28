//! Pantalla Estadística: límites de control de los factores de medidor (API MPMS 13.2, Anexo C)
//! e incertidumbre de medición (API MPMS 13.3), con un modo por cálculo.

use crate::form::Screen;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, Kind, ModForm, Problem, Spec, block, fx, lines, localize_cite, need_count,
    need_nonneg, norm_problem, numbers, opt_pos, pick, plain, row, step,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms13_2 as c2;
use api_core::mpms13_3 as c3;

const RANGE: &[&str] = &["rango"];
const TRIALS: &[&str] = &["corridas"];
const TYPE_A: &[&str] = &["tipoa"];
const BY_RANGE: &[&str] = &["porrango"];
const COMB: &[&str] = &["combinada"];

const fn f(
    key: &'static str,
    label: [&'static str; 3],
    kind: Kind,
    optional: bool,
    hint: Option<[&'static str; 3]>,
    modes: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        kind,
        optional,
        hint,
        modes,
        when: None,
        half: false,
        signed: false,
        qty: false,
        qty_when: None,
    }
}

static FIELDS: [Field; 10] = [
    f(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        Kind::Choice(&[
            (
                "xmr",
                [
                    "Límites: gráfico XmR (13.2)",
                    "Limits: XmR chart (13.2)",
                    "Limites: gráfico XmR (13.2)",
                ],
            ),
            (
                "rango",
                [
                    "Límites: rango de las corridas (13.2)",
                    "Limits: range of the runs (13.2)",
                    "Limites: faixa das corridas (13.2)",
                ],
            ),
            (
                "corridas",
                [
                    "Límites: factores de prueba (13.2)",
                    "Limits: trial factors (13.2)",
                    "Limites: fatores de prova (13.2)",
                ],
            ),
            (
                "tipoa",
                [
                    "Tipo A: valores repetidos (13.3)",
                    "Type A: repeated values (13.3)",
                    "Tipo A: valores repetidos (13.3)",
                ],
            ),
            (
                "porrango",
                [
                    "Con el rango de n valores (13.3)",
                    "From the range of n values (13.3)",
                    "Pela faixa de n valores (13.3)",
                ],
            ),
            (
                "combinada",
                [
                    "Combinada y expandida (13.3)",
                    "Combined and expanded (13.3)",
                    "Combinada e expandida (13.3)",
                ],
            ),
        ]),
        false,
        None,
        &[],
    ),
    f(
        "mf",
        [
            "Factores de medidor (MF), en orden",
            "Meter factors (MF), in order",
            "Fatores do medidor (MF), em ordem",
        ],
        Kind::Area,
        false,
        Some([
            "Separados por espacios o renglones, del más viejo al más nuevo.",
            "Separated by spaces or lines, oldest first.",
            "Separados por espaços ou linhas, do mais antigo ao mais novo.",
        ]),
        &["xmr", "rango"],
    ),
    f(
        "rr",
        [
            "Rango de las corridas de cada MF (%)",
            "Run range of each MF (%)",
            "Faixa das corridas de cada MF (%)",
        ],
        Kind::Area,
        false,
        Some([
            "Uno por MF, en el mismo orden.",
            "One per MF, in the same order.",
            "Um por MF, na mesma ordem.",
        ]),
        RANGE,
    ),
    f(
        "n",
        [
            "Corridas por MF (n)",
            "Runs per MF (n)",
            "Corridas por MF (n)",
        ],
        Kind::Num,
        false,
        None,
        RANGE,
    ),
    f(
        "pruebas",
        [
            "Factores de prueba: un MF por renglón",
            "Trial factors: one MF per line",
            "Fatores de prova: um MF por linha",
        ],
        Kind::Area,
        false,
        Some([
            "Cada renglón con los factores de sus corridas; todos con las mismas corridas.",
            "Each line with the factors of its runs; all with the same number of runs.",
            "Cada linha com os fatores das suas corridas; todas com as mesmas corridas.",
        ]),
        TRIALS,
    ),
    f(
        "valores",
        ["Valores repetidos", "Repeated values", "Valores repetidos"],
        Kind::Area,
        false,
        None,
        TYPE_A,
    ),
    f(
        "w",
        [
            "Rango de los valores (w)",
            "Range of the values (w)",
            "Faixa dos valores (w)",
        ],
        Kind::Num,
        false,
        None,
        BY_RANGE,
    ),
    f(
        "nv",
        [
            "Número de valores (n, 2 a 25)",
            "Number of values (n, 2 to 25)",
            "Número de valores (n, 2 a 25)",
        ],
        Kind::Num,
        false,
        None,
        BY_RANGE,
    ),
    f(
        "componentes",
        [
            "Componentes: c, u y grupo por renglón",
            "Components: c, u and group per line",
            "Componentes: c, u e grupo por linha",
        ],
        Kind::Area,
        false,
        Some([
            "Coeficiente de sensibilidad, incertidumbre estándar y, si está correlacionada, un número de grupo (correlación +1 dentro del grupo; si es −1, cambia el signo de c). Todas relativas o todas absolutas.",
            "Sensitivity coefficient, standard uncertainty and, if correlated, a group number (correlation +1 within the group; if it is −1, change the sign of c). All relative or all absolute.",
            "Coeficiente de sensibilidade, incerteza padrão e, se correlacionada, um número de grupo (correlação +1 dentro do grupo; se for −1, troque o sinal de c). Todas relativas ou todas absolutas.",
        ]),
        COMB,
    ),
    f(
        "k",
        [
            "Factor de cobertura k (opcional, 2)",
            "Coverage factor k (optional, 2)",
            "Fator de abrangência k (opcional, 2)",
        ],
        Kind::Num,
        true,
        None,
        COMB,
    ),
];

fn bad(lang: Lang, t: [&'static str; 3]) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

/// Mensajes de datos insuficientes, uno por modo.
const TWO_TRIALS: [&str; 3] = [
    "Hacen falta al menos dos pruebas, todas con el mismo número de corridas.",
    "At least two provings are needed, all with the same number of runs.",
    "São precisas pelo menos duas provas, todas com o mesmo número de corridas.",
];
const TWO_VALUES: [&str; 3] = [
    "Hacen falta al menos dos valores repetidos.",
    "At least two repeated values are needed.",
    "São precisos pelo menos dois valores repetidos.",
];
const TWO_MF: [&str; 3] = [
    "Hacen falta al menos dos factores de medidor.",
    "At least two meter factors are needed.",
    "São precisos pelo menos dois fatores do medidor.",
];

/// Nota de los límites con menos de siete MF (13.2 Anexo C.1.4: se recalculan con cada prueba
/// hasta reunir siete).
const FEW_MF: [&str; 3] = [
    "Con menos de 7 MF los límites aún dicen poco: se recalculan con cada prueba hasta reunir 7 (Anexo C.1.4).",
    "With fewer than 7 MF the limits still say little: they are recalculated at each proving until there are 7 (Annex C.1.4).",
    "Com menos de 7 MF os limites ainda dizem pouco: são recalculados a cada prova até reunir 7 (Anexo C.1.4).",
];

/// Bloque de los límites de control, con la nota si son pocos MF.
fn limits_block(lang: Lang, title: &[&'static str; 3], l: &c2::Limits, mfs: usize) -> Block {
    block(lang, title, limits_rows(lang, l)).with_note_if(mfs < 7, pick(lang, &FEW_MF))
}

fn limits_rows(lang: Lang, l: &c2::Limits) -> Vec<crate::conv::Row> {
    let mut v = vec![
        row(
            lang,
            pick(lang, &["Promedio de los MF", "Average MF", "Média dos MF"]),
            r(l.avg, 1e-5),
            5,
            l.avg,
            7,
        ),
        row(
            lang,
            pick(lang, &["Límite superior", "Upper limit", "Limite superior"]),
            r(l.upper, 1e-5),
            5,
            l.upper,
            7,
        ),
        row(
            lang,
            pick(lang, &["Límite inferior", "Lower limit", "Limite inferior"]),
            r(l.lower, 1e-5),
            5,
            l.lower,
            7,
        ),
    ];
    if let (Some(m), Some(u)) = (l.avg_mr, l.upper_mr) {
        v.push(row(
            lang,
            pick(
                lang,
                &[
                    "Rango móvil promedio",
                    "Average moving range",
                    "Amplitude móvel média",
                ],
            ),
            r(m, 1e-6),
            6,
            m,
            8,
        ));
        v.push(row(
            lang,
            pick(
                lang,
                &[
                    "Límite superior del rango",
                    "Upper range limit",
                    "Limite superior da amplitude",
                ],
            ),
            r(u, 1e-5),
            5,
            u,
            8,
        ));
    } else {
        v.push(row(lang, "t / √n", r(l.k, 1e-5), 5, l.k, 7));
    }
    v
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let title = [
        "Límites de control",
        "Control limits",
        "Limites de controle",
    ];
    match f.get("modo") {
        "rango" => {
            let mfs = numbers(f.get("mf"))?;
            let rr = numbers(f.get("rr"))?;
            if rr.iter().any(|x| *x < 0.0) {
                return Err(Problem::Negative("rr"));
            }
            let n = need_count(f, "n", 2, 10)?;
            let l = c2::limits_from_range(&mfs, &rr, n).map_err(|e| {
                norm_problem(
                    lang,
                    &e,
                    pick(
                        lang,
                        &[
                            "Hacen falta al menos dos MF, un rango por cada uno y n entre 2 y 10.",
                            "At least two MF, one range for each and n between 2 and 10 are needed.",
                            "São precisos pelo menos dois MF, uma faixa para cada um e n entre 2 e 10.",
                        ],
                    ),
                )
            })?;
            Ok(vec![limits_block(lang, &title, &l, mfs.len())])
        }
        "corridas" => {
            let t = lines(f.get("pruebas"))?;
            let l = c2::limits_from_trials(&t)
                .map_err(|e| norm_problem(lang, &e, pick(lang, &TWO_TRIALS)))?;
            Ok(vec![limits_block(lang, &title, &l, t.len())])
        }
        "tipoa" => {
            let v = numbers(f.get("valores"))?;
            let a = c3::type_a(&v).map_err(|e| norm_problem(lang, &e, pick(lang, &TWO_VALUES)))?;
            let t = type_a_rounded(&v, &a);
            Ok(vec![
                block(
                    lang,
                    &[
                        "Incertidumbre Tipo A",
                        "Type A uncertainty",
                        "Incerteza Tipo A",
                    ],
                    vec![
                        row(
                            lang,
                            pick(lang, &["Promedio", "Mean", "Média"]),
                            t.mean.0,
                            t.mean.1,
                            a.mean,
                            t.mean.1 + 3,
                        ),
                        row(
                            lang,
                            pick(
                                lang,
                                &[
                                    "Desviación estándar, s",
                                    "Standard deviation, s",
                                    "Desvio padrão, s",
                                ],
                            ),
                            t.s.0,
                            t.s.1,
                            a.s,
                            t.s.1 + 3,
                        ),
                        row(lang, "u = s / √n", t.u.0, t.u.1, a.u, t.u.1 + 3),
                    ]
                    .into_iter()
                    // u (%) como en 13.3 §5.5.5.4: u y el promedio ya redondeados (el ejemplo 1 da
                    // 0,0000927 × 100 / 0,97444 = 0,00951 %), sobre el promedio sin signo. Con
                    // promedio cero no hay porcentaje.
                    .chain(
                        t.percent
                            .map(|p| row(lang, "u (%)", r(p, 1e-5), 5, a.u_rel.abs() * 100.0, 8)),
                    )
                    .collect(),
                )
                .with_note_if(
                    t.percent.is_none(),
                    pick(
                        lang,
                        &[
                            "Con promedio cero no hay incertidumbre en porcentaje.",
                            "With a zero mean there is no percentage uncertainty.",
                            "Com média zero não há incerteza em porcentagem.",
                        ],
                    ),
                ),
            ])
        }
        "porrango" => {
            let w = need_nonneg(f, "w")?;
            let n = need_count(f, "nv", 2, 25)?;
            let (s, u) = c3::from_range(w, n).map_err(|e| {
                norm_problem(
                    lang,
                    &e,
                    pick(
                        lang,
                        &[
                            "n debe estar entre 2 y 25.",
                            "n must be between 2 and 25.",
                            "n deve estar entre 2 e 25.",
                        ],
                    ),
                )
            })?;
            Ok(vec![block(
                lang,
                &[
                    "Incertidumbre con el rango",
                    "Uncertainty from the range",
                    "Incerteza pela faixa",
                ],
                vec![
                    row(lang, "s = w / D(n)", r(s, 1e-6), 6, s, 9),
                    row(lang, "u = s / √n", r(u, 1e-7), 7, u, 10),
                ],
            )
            .with_note_if(
                n >= 12,
                pick(
                    lang,
                    &[
                        "Con 12 valores o más, el rango es una aproximación más pobre: mejor la Tipo A con todos los valores (Anexo E).",
                        "With 12 or more values the range is a poorer approximation: better the Type A with all the values (Annex E).",
                        "Com 12 valores ou mais, a faixa é uma aproximação mais pobre: melhor a Tipo A com todos os valores (Anexo E).",
                    ],
                ),
            )])
        }
        "combinada" => {
            let rows = lines(f.get("componentes"))?;
            // u no es negativa y el grupo es un entero (1,2 y 1,8 no son el mismo grupo).
            let bad_row = |l: &Vec<f64>| {
                l.len() < 2
                    || l.len() > 3
                    || l[1] < 0.0
                    || l.get(2).is_some_and(|g| g.fract() != 0.0 || *g < 0.0)
            };
            if rows.is_empty() || rows.iter().any(bad_row) {
                return Err(bad(
                    lang,
                    [
                        "Cada componente lleva c y u (no negativa) y, si está correlacionada, su grupo (un entero).",
                        "Each component takes c and u (not negative) and, if correlated, its group (a whole number).",
                        "Cada componente leva c e u (não negativa) e, se for correlacionada, o seu grupo (um inteiro).",
                    ],
                ));
            }
            let mut unc = Vec::new();
            let mut groups: std::collections::BTreeMap<i64, Vec<c3::Correlated>> =
                Default::default();
            for l in &rows {
                match l.get(2).copied().filter(|g| *g != 0.0) {
                    None => unc.push(c3::Component { c: l[0], u: l[1] }),
                    Some(g) => groups.entry(g as i64).or_default().push(c3::Correlated {
                        r: 1.0,
                        c: l[0],
                        u: l[1],
                    }),
                }
            }
            let groups: Vec<Vec<c3::Correlated>> = groups.into_values().collect();
            let uc = c3::combine(&unc, &groups);
            let k = opt_pos(f, "k")?.unwrap_or(2.0);
            let big = c3::expanded(uc, k);
            Ok(vec![block(
                lang,
                &[
                    "Incertidumbre combinada",
                    "Combined uncertainty",
                    "Incerteza combinada",
                ],
                vec![
                    plain(
                        pick(lang, &["Componentes", "Components", "Componentes"]),
                        rows.len().to_string(),
                    ),
                    {
                        let (v, d) = sig(uc, 3);
                        row(lang, "u_c", v, d, uc, 10)
                    },
                    {
                        let (v, d) = u95(big);
                        row(
                            lang,
                            &format!("U (k = {})", crate::i18n::n(lang, format!("{k}"))),
                            v,
                            d,
                            big,
                            10,
                        )
                    },
                ],
            )])
        }
        _ => {
            let mfs = numbers(f.get("mf"))?;
            let l =
                c2::limits_xmr(&mfs).map_err(|e| norm_problem(lang, &e, pick(lang, &TWO_MF)))?;
            Ok(vec![limits_block(
                lang,
                &[
                    "Límites de control (XmR)",
                    "Control limits (XmR)",
                    "Limites de controle (XmR)",
                ],
                &l,
                mfs.len(),
            )])
        }
    }
}

/// Redondeo a `n` cifras significativas (mitad hacia arriba): valor y decimales que se muestran.
/// La u_c se reporta con tres (Anexo B.1: u = 0,0339 %). Así una u pequeña nunca sale 0,0000.
fn sig(x: f64, n: i32) -> (f64, usize) {
    if x == 0.0 || !x.is_finite() {
        return (x, (n - 1).max(0) as usize);
    }
    let order = |x: f64| x.abs().log10().floor() as i32;
    let mut d = n - 1 - order(x);
    let mut v = round_to(x, d);
    // Si al redondear sube de orden (0,0996 → 0,10), se quita un decimal.
    if v != 0.0 && n - 1 - order(v) < d {
        d -= 1;
        v = round_to(x, d);
    }
    (v, d.max(0) as usize)
}

/// Redondeo a `d` decimales; con `d` negativo, a decenas, centenas, etc.
fn round_to(x: f64, d: i32) -> f64 {
    if d >= 0 {
        c3::round(x, 10f64.powi(-d))
    } else {
        let k = 10f64.powi(-d);
        c3::round(x / k, 1.0) * k
    }
}

/// U expandida para reportar (13.3 Anexo D, §D.3): dos cifras significativas si empieza por 1 y
/// una si empieza de 2 a 9 (Anexo B.1: 0,07 %; B.3: 0,6 %; ejemplo B2: 0,12 L).
fn u95(x: f64) -> (f64, usize) {
    // Con doce cifras, un 0,2 guardado como 0,19999999999999998 empieza por 2.
    let first = sig(x, 12).0;
    let starts_with_one =
        first > 0.0 && first / 10f64.powi(first.log10().floor() as i32) < 2.0 - 1e-9;
    sig(x, if starts_with_one { 2 } else { 1 })
}

/// Tipo A redondeada para la pantalla: valor y decimales de cada renglón.
struct TypeARounded {
    mean: (f64, usize),
    s: (f64, usize),
    u: (f64, usize),
    /// u en % del promedio, con los dos ya redondeados; `None` con promedio cero.
    percent: Option<f64>,
}

/// Promedio a 5 decimales, s a 6 y u a 7, como el ejemplo 1 de 13.3 §5.5.5.4 (factores de
/// medidor). Con valores mucho menores que un MF se dan los decimales que hagan falta para
/// conservar las cifras de ese ejemplo: cinco en el promedio y tres en s y u (criterio nuestro).
fn type_a_rounded(values: &[f64], a: &c3::TypeA) -> TypeARounded {
    let at_least = |x: f64, dec: usize, figures: i32| {
        let d = sig(x, figures).1.max(dec);
        (r(x, 10f64.powi(-(d as i32))), d)
    };
    let top = values.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    // Un promedio que solo es el resto de sumar valores que se anulan cuenta como cero.
    let zero = a.mean.abs() <= top * 1e-12;
    let mean = if zero {
        (0.0, 5)
    } else {
        at_least(a.mean, 5, 5)
    };
    let u = at_least(a.u, 7, 3);
    TypeARounded {
        mean,
        s: at_least(a.s, 6, 3),
        u,
        percent: (!zero).then_some(u.0 * 100.0 / mean.0.abs()),
    }
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt()
}

/// Pasos de los límites: promedio de los MF, desviación promedio (o rango móvil), factor y
/// límites, con los mismos valores del bloque.
fn limits_steps(
    lang: Lang,
    sec: &str,
    mfs: &[f64],
    s_avg: Option<(f64, String)>,
    l: &c2::Limits,
    out: &mut Vec<Step>,
) {
    let sec = localize_cite(lang, sec);
    out.push(step(
        pick(lang, &["Promedio de los MF", "Average MF", "Média dos MF"]),
        &sec,
        format!("{} MF", mfs.len()),
        l.avg,
        8,
        "",
    ));
    let (spread, spread_name) = match (l.avg_mr, s_avg) {
        (Some(mr), _) => {
            out.push(step(
                pick(
                    lang,
                    &[
                        "Rango móvil promedio",
                        "Average moving range",
                        "Amplitude móvel média",
                    ],
                ),
                &sec,
                format!(
                    "{} {}",
                    mfs.len() - 1,
                    pick(
                        lang,
                        &[
                            "rangos entre MF seguidos",
                            "ranges between consecutive MF",
                            "amplitudes entre MF seguidos"
                        ]
                    )
                ),
                mr,
                8,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Límite superior del rango",
                        "Upper range limit",
                        "Limite superior da amplitude",
                    ],
                ),
                &sec,
                format!(
                    "{} {}; {} 3,267",
                    pick(lang, &["rango móvil", "moving range", "amplitude móvel"]),
                    fx(lang, mr, 8),
                    pick(lang, &["factor", "factor", "fator"])
                )
                .replace("3,267", &crate::i18n::n(lang, "3.267")),
                3.267 * mr,
                8,
                "",
            ));
            (
                mr,
                pick(lang, &["rango móvil", "moving range", "amplitude móvel"]),
            )
        }
        (None, Some((s, data))) => {
            out.push(step(
                pick(
                    lang,
                    &[
                        "Desviación estándar promedio",
                        "Average standard deviation",
                        "Desvio padrão médio",
                    ],
                ),
                &sec,
                data,
                s,
                9,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Factor de Student entre √n",
                        "Student factor over √n",
                        "Fator de Student sobre √n",
                    ],
                ),
                &localize_cite(lang, "MPMS 13.2 Anexo C.1.1"),
                format!("ν = {}; 99,7 %", mfs.len() - 1)
                    .replace("99,7", &crate::i18n::n(lang, "99.7")),
                l.k,
                7,
                "",
            ));
            (s, pick(lang, &["desviación", "deviation", "desvio"]))
        }
        _ => return,
    };
    let factor = fx(lang, l.k, 5);
    for (name, value) in [
        (
            pick(lang, &["Límite superior", "Upper limit", "Limite superior"]),
            l.upper,
        ),
        (
            pick(lang, &["Límite inferior", "Lower limit", "Limite inferior"]),
            l.lower,
        ),
    ] {
        out.push(step(
            name,
            &sec,
            format!(
                "{} {}; {spread_name} {}; {} {factor}",
                pick(lang, &["promedio", "average", "média"]),
                fx(lang, l.avg, 8),
                fx(lang, spread, 8),
                pick(lang, &["factor", "factor", "fator"])
            ),
            value,
            8,
            "",
        ));
    }
}

/// Pasos de cada modo, sin ecuaciones: qué se calcula, la sección, los datos y el resultado sin
/// redondear. Se omiten si el cálculo no sale.
fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    compute(f, lang).ok()?;
    let mut out = Vec::new();
    match f.get("modo") {
        "rango" => {
            let mfs = numbers(f.get("mf")).ok()?;
            let rr = numbers(f.get("rr")).ok()?;
            let n = need_count(f, "n", 2, 10).ok()?;
            let d = c2::d2(n)?;
            let each: Vec<f64> = mfs
                .iter()
                .zip(&rr)
                .map(|(m, x)| x * m / 100.0 / d)
                .collect();
            let l = c2::limits_from_range(&mfs, &rr, n).ok()?;
            limits_steps(
                lang,
                "MPMS 13.2 Anexo C.1.2",
                &mfs,
                Some((
                    mean(&each),
                    format!("{} MF; n = {n}; d2 = {}", mfs.len(), fx(lang, d, 3)),
                )),
                &l,
                &mut out,
            );
        }
        "corridas" => {
            let t = lines(f.get("pruebas")).ok()?;
            let l = c2::limits_from_trials(&t).ok()?;
            let mfs: Vec<f64> = t.iter().map(|x| mean(x)).collect();
            for (i, x) in t.iter().enumerate() {
                out.push(step(
                    &format!("MF {}", i + 1),
                    &localize_cite(lang, "MPMS 13.2 Anexo C.1.1"),
                    format!(
                        "{} {}",
                        x.len(),
                        pick(lang, &["corridas", "runs", "corridas"])
                    ),
                    mfs[i],
                    8,
                    "",
                ));
            }
            let s = mean(&t.iter().map(|x| sd(x)).collect::<Vec<_>>());
            limits_steps(
                lang,
                "MPMS 13.2 Anexo C.1.1",
                &mfs,
                Some((s, format!("{} MF; n = {}", t.len(), t[0].len()))),
                &l,
                &mut out,
            );
        }
        "tipoa" => {
            let v = numbers(f.get("valores")).ok()?;
            let a = c3::type_a(&v).ok()?;
            let t = type_a_rounded(&v, &a);
            let sec = localize_cite(lang, "MPMS 13.3 §5.5.5, Ec. 4");
            out.push(step(
                pick(lang, &["Promedio", "Mean", "Média"]),
                &sec,
                format!("n = {}", v.len()),
                a.mean,
                t.mean.1 + 4,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Desviación estándar, s",
                        "Standard deviation, s",
                        "Desvio padrão, s",
                    ],
                ),
                &sec,
                format!("n = {}", v.len()),
                a.s,
                t.s.1 + 3,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Incertidumbre estándar, u",
                        "Standard uncertainty, u",
                        "Incerteza padrão, u",
                    ],
                ),
                &sec,
                format!("s = {}; n = {}", fx(lang, t.s.0, t.s.1), v.len()),
                a.u,
                t.u.1 + 3,
                "",
            ));
            if let Some(percent) = t.percent {
                out.push(step(
                    pick(
                        lang,
                        &[
                            "Incertidumbre relativa",
                            "Relative uncertainty",
                            "Incerteza relativa",
                        ],
                    ),
                    &localize_cite(lang, "MPMS 13.3 §5.5.5.4"),
                    format!(
                        "u = {}; {} {}",
                        fx(lang, t.u.0, t.u.1),
                        pick(lang, &["promedio", "mean", "média"]),
                        fx(lang, t.mean.0, t.mean.1)
                    ),
                    percent,
                    8,
                    "%",
                ));
            }
        }
        "porrango" => {
            let w = need_nonneg(f, "w").ok()?;
            let n = need_count(f, "nv", 2, 25).ok()?;
            let d = c3::d_n(n)?;
            let (s, u) = c3::from_range(w, n).ok()?;
            let sec = localize_cite(lang, "MPMS 13.3 Anexo E");
            out.push(step(
                pick(
                    lang,
                    &[
                        "Desviación estándar con el rango, s",
                        "Standard deviation from the range, s",
                        "Desvio padrão pela faixa, s",
                    ],
                ),
                &sec,
                format!(
                    "w = {}; n = {n}; D(n) = {}",
                    crate::i18n::n(lang, f.get("w").trim()),
                    fx(lang, d, 3)
                ),
                s,
                9,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Incertidumbre estándar, u",
                        "Standard uncertainty, u",
                        "Incerteza padrão, u",
                    ],
                ),
                &sec,
                format!("s = {}; n = {n}", fx(lang, s, 9)),
                u,
                10,
                "",
            ));
        }
        "combinada" => {
            let rows = lines(f.get("componentes")).ok()?;
            let sec = localize_cite(lang, "MPMS 13.3 §5.8, Ec. 7, 7a y 7b");
            let mut groups: std::collections::BTreeMap<i64, f64> = Default::default();
            let mut unc = Vec::new();
            for (i, l) in rows.iter().enumerate() {
                let cu = l[0] * l[1];
                let g = l.get(2).copied().filter(|g| *g != 0.0);
                out.push(step(
                    &format!(
                        "{} {}, c · u",
                        pick(lang, &["Componente", "Component", "Componente"]),
                        i + 1
                    ),
                    &sec,
                    match g {
                        Some(g) => format!(
                            "c = {}; u = {}; {} {}",
                            crate::i18n::n(lang, l[0].to_string()),
                            crate::i18n::n(lang, l[1].to_string()),
                            pick(lang, &["grupo", "group", "grupo"]),
                            g as i64
                        ),
                        None => format!(
                            "c = {}; u = {}",
                            crate::i18n::n(lang, l[0].to_string()),
                            crate::i18n::n(lang, l[1].to_string())
                        ),
                    },
                    cu,
                    10,
                    "",
                ));
                match g {
                    Some(g) => *groups.entry(g as i64).or_default() += cu,
                    None => unc.push(c3::Component { c: l[0], u: l[1] }),
                }
            }
            for (g, sum) in &groups {
                out.push(step(
                    &format!(
                        "{} {g}",
                        pick(
                            lang,
                            &[
                                "Suma del grupo correlacionado",
                                "Sum of correlated group",
                                "Soma do grupo correlacionado"
                            ]
                        )
                    ),
                    &localize_cite(lang, "MPMS 13.3 §5.8, Ec. 7b"),
                    pick(
                        lang,
                        &[
                            "correlación +1: se suman antes de elevar al cuadrado",
                            "correlation +1: added before squaring",
                            "correlação +1: somam-se antes de elevar ao quadrado",
                        ],
                    )
                    .to_string(),
                    *sum,
                    10,
                    "",
                ));
            }
            let grouped: Vec<Vec<c3::Correlated>> = {
                let mut m: std::collections::BTreeMap<i64, Vec<c3::Correlated>> =
                    Default::default();
                for l in &rows {
                    if let Some(g) = l.get(2).copied().filter(|g| *g != 0.0) {
                        m.entry(g as i64).or_default().push(c3::Correlated {
                            r: 1.0,
                            c: l[0],
                            u: l[1],
                        });
                    }
                }
                m.into_values().collect()
            };
            let uc = c3::combine(&unc, &grouped);
            out.push(step(
                pick(
                    lang,
                    &[
                        "Incertidumbre combinada, u_c",
                        "Combined uncertainty, u_c",
                        "Incerteza combinada, u_c",
                    ],
                ),
                &sec,
                format!(
                    "{} {}",
                    rows.len(),
                    pick(lang, &["componentes", "components", "componentes"])
                ),
                uc,
                10,
                "",
            ));
            let k = opt_pos(f, "k").ok()?.unwrap_or(2.0);
            out.push(step(
                pick(
                    lang,
                    &[
                        "Incertidumbre expandida, U",
                        "Expanded uncertainty, U",
                        "Incerteza expandida, U",
                    ],
                ),
                &localize_cite(lang, "MPMS 13.3 §5.9"),
                format!(
                    "u_c = {}; k = {}",
                    fx(lang, uc, 10),
                    crate::i18n::n(lang, format!("{k}"))
                ),
                c3::expanded(uc, k),
                10,
                "",
            ));
        }
        _ => {
            let mfs = numbers(f.get("mf")).ok()?;
            let l = c2::limits_xmr(&mfs).ok()?;
            limits_steps(lang, "MPMS 13.2 Anexo C.1.3", &mfs, None, &l, &mut out);
        }
    }
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    match f.get("modo") {
        "rango" => "API MPMS 13.2 (2018) §8.4 y Anexo C.1.2".to_string(),
        "corridas" => "API MPMS 13.2 (2018) §8.4 y Anexo C.1.1".to_string(),
        "tipoa" => "API MPMS 13.3 (2017) §5.5.5, Ec. 4".to_string(),
        "porrango" => "API MPMS 13.3 (2017) Anexo E".to_string(),
        "combinada" => "API MPMS 13.3 (2017) §4.17, §5.8, §5.9 y §D.3, Ec. 7, 7a y 7b".to_string(),
        _ => "API MPMS 13.2 (2018) §8.4 y Anexo C.1.3".to_string(),
    }
}

pub static SPEC: Spec = Spec {
    screen: Screen::Stats,
    title: [
        "Factores e incertidumbre",
        "Factors and uncertainty",
        "Fatores e incerteza",
    ],
    intro: [
        "Límites de control de los factores de medidor y la incertidumbre de una medición. La norma 13.2 no obliga ningún límite: son una herramienta para fijar los propios.",
        "Control limits for meter factors and the uncertainty of a measurement. Standard 13.2 mandates no limit: they are a tool to set your own.",
        "Limites de controle dos fatores do medidor e a incerteza de uma medição. A norma 13.2 não obriga nenhum limite: são uma ferramenta para fixar os próprios.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[("modo", "tipoa")],
    steps,
};

/// API MPMS 13.3 §5.5.5.4, ejemplo 1: cinco factores de prueba.
#[cfg(test)]
pub const EJ1: &str =
    "?pantalla=estadistica&modo=tipoa&valores=0.9745%200.9741%200.9746%200.9744%200.9746";
/// Anexo B.1: MF de un probador bidireccional (u relativas, en %).
#[cfg(test)]
pub const B1: &str = "?pantalla=estadistica&modo=combinada&componentes=1%200.0128%0A1%200.0014%0A1%200.0077%0A-1%200.0042%0A1%200.0092%0A1%200.0287%0A1%200.0638%201%0A-1%200.0638%201%0A1%200.0111%202%0A-1%200.0111%202";

#[cfg(test)]
mod tests {
    use super::*;

    fn get(b: &[Block], u: &str) -> String {
        b.iter()
            .flat_map(|b| b.rows.iter())
            .find(|r| r.unit == u)
            .unwrap()
            .rounded
            .clone()
    }

    #[test]
    fn example_1_type_a() {
        let (f, p) = SPEC.parse_query(EJ1);
        assert!(p.is_empty(), "{p:?}");
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Promedio"), "0,97444");
        assert_eq!(get(&b, "Desviación estándar, s"), "0,000207");
        assert_eq!(get(&b, "u = s / √n"), "0,0000927");
        assert_eq!(get(&b, "u (%)"), "0,00951");
    }

    #[test]
    fn example_2_range_and_annex_b1() {
        let (f, _) = SPEC.parse_query("?modo=porrango&w=0.0005&nv=5");
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, "s = w / D(n)"), "0.000215");
        assert_eq!(get(&b, "u = s / √n"), "0.0000961");
        // B.1: en %, u = 0,0339 y U = 0,07, tal como los reporta la norma.
        let (f, p) = SPEC.parse_query(B1);
        assert!(p.is_empty(), "{p:?}");
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, "u_c"), "0.0339");
        assert_eq!(get(&b, "U (k = 2)"), "0.07");
    }

    #[test]
    fn small_uncertainty_is_never_zero() {
        // Antes salía U = 0,0000 con u = 0,00002.
        let (f, _) = SPEC.parse_query("?modo=combinada&componentes=1%200.00002");
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "u_c"), "0,0000200");
        assert_eq!(get(&b, "U (k = 2)"), "0,00004");
        // Con la u del ejemplo 1 de 13.3, U = 0,0001854: empieza por 1, dos cifras.
        let (f, _) = SPEC.parse_query("?modo=combinada&componentes=1%200.0000927");
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "U (k = 2)"), "0,00019");
        assert_eq!(sig(0.0996, 1), (0.1, 1));
        assert_eq!(sig(1234.0, 3), (1230.0, 0));
    }

    /// 13.3 §D.3: la U que empieza por 1 va con dos cifras; de 2 a 9, con una.
    #[test]
    fn expanded_uncertainty_starting_with_one_has_two_figures() {
        let u = |components: &str| {
            let q = format!("?modo=combinada&componentes={components}");
            get(
                &compute(&SPEC.parse_query(&q).0, Lang::Es).unwrap(),
                "U (k = 2)",
            )
        };
        assert_eq!(u("1%200.07"), "0,14");
        assert_eq!(u("1%200.075"), "0,15");
        assert_eq!(u("1%200.1"), "0,2");
        assert_eq!(u("1%200.045"), "0,09");
        assert_eq!(u("1%208.2"), "16");
        assert_eq!(u("1%2070"), "140");
        assert_eq!(u("1%20160"), "300");
        assert_eq!(u95(0.19999999999999998), (0.2, 1));
        // Anexo B, ejemplo B2: dos medidas de 100 L, r = +1; la norma da U = 0,12 L.
        assert_eq!(u("1%200.03%201%0A1%200.03%201"), "0,12");
        // Anexo B.3 (medidor de orificio): u = 0,3225 % con las u ya redondeadas (la norma, sin
        // redondearlas, 0,3222 %) y U = 0,6 %. La r = −1 de Zf1 entra con el signo de c.
        let b3 = "1%200.119%201%0A-0.5%200.130%201%0A0.5%200.070%201%0A0.5%200.050%0A1%200.300\
                  %0A-0.12%200.042%0A2.13%200.009%0A1%200.005%0A0.5%200.080%0A0.5%200.094%0A-0.5%200.071";
        assert_eq!(u(b3), "0,6");
    }

    /// Anexo E, ejemplos 1 y 2: la u de 5 corridas en 0,05 % y de 3 en 0,02 %. Con 12 o más, nota.
    #[test]
    fn annex_e_ranges() {
        let run = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap();
        // Por la t de Student al 95 % (2,7765 y 4,3027) dan 0,027 % y 0,029 %.
        let b = run("?modo=porrango&w=0.05&nv=5");
        assert_eq!(get(&b, "u = s / √n"), "0,0096134");
        assert_eq!(r(0.0096134 * 2.7765, 1e-3), 0.027);
        assert!(b[0].notes.is_empty());
        let b = run("?modo=porrango&w=0.02&nv=3");
        assert_eq!(get(&b, "u = s / √n"), "0,0068204");
        assert_eq!(r(0.0068204 * 4.3027, 1e-3), 0.029);
        assert!(run("?modo=porrango&w=0.05&nv=11")[0].notes.is_empty());
        assert!(run("?modo=porrango&w=0.05&nv=12")[0].notes[0].contains("Anexo E"));
    }

    /// 13.2 Anexo C.1.4: con menos de siete MF, nota.
    #[test]
    fn few_meter_factors_have_a_note() {
        let notes = |q: &str| {
            compute(&SPEC.parse_query(q).0, Lang::Es).unwrap()[0]
                .notes
                .len()
        };
        let six = "?modo=xmr&mf=1.0001%201.0003%200.9999%201.0002%201.0001%201.0000";
        assert_eq!(notes(six), 1);
        assert_eq!(notes(&format!("{six}%201.0002")), 0);
        assert_eq!(notes("?modo=corridas&pruebas=1%201.0001%0A1%201.0002"), 1);
        assert_eq!(notes("?modo=rango&mf=1%201.001&rr=0.03%200.03&n=5"), 1);
    }

    /// Tipo A con valores que no son MF: sin perder cifras, sin porcentaje negativo y sin decir
    /// «promedio cero» cuando no lo es.
    #[test]
    fn type_a_away_from_meter_factors() {
        let run = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap();
        let b = run("?modo=tipoa&valores=0.000012%200.000014%200.000018");
        assert_eq!(get(&b, "Promedio"), "0,000014667");
        assert_eq!(get(&b, "u = s / √n"), "0,00000176");
        // Antes 18 %; sin redondear, 12,03 %.
        let p: f64 = get(&b, "u (%)").replace(',', ".").parse().unwrap();
        assert!((p - 12.03).abs() < 0.05, "{p}");
        let b = run("?modo=tipoa&valores=0.000001%200.000002%200.000003");
        assert!(b[0].notes.is_empty());
        assert_eq!(get(&b, "Promedio"), "0,0000020000");
        let b = run("?modo=tipoa&valores=-10.1%20-10.2%20-10.3");
        assert_eq!(get(&b, "Promedio"), "-10,20000");
        assert_eq!(get(&b, "u (%)"), "0,56603");
        // Valores que se anulan: el promedio es cero, aunque la suma deje un resto.
        let b = run("?modo=tipoa&valores=-0.3%200.1%200.2");
        assert!(b[0].rows.iter().all(|r| r.unit != "u (%)"));
        // Los pasos usan los mismos números.
        let (f, _) = SPEC.parse_query("?modo=tipoa&valores=-10.1%20-10.2%20-10.3");
        let st = steps(&f, Lang::Es).unwrap();
        assert_eq!(r(st.last().unwrap().value, 1e-5), 0.56603);
    }

    /// Tipo A con promedio cero: sin «inf», con una nota.
    #[test]
    fn type_a_with_zero_mean_has_no_percentage() {
        let (f, _) = SPEC.parse_query("?modo=tipoa&valores=-0.1%200.1%200");
        let b = compute(&f, Lang::Es).unwrap();
        assert!(b[0].rows.iter().all(|r| r.unit != "u (%)"));
        assert!(b[0].rows.iter().all(|r| !r.rounded.contains("inf")));
        assert_eq!(b[0].notes.len(), 1);
    }

    /// Pasos del ejemplo 1 de §5.5.5.4 y del Anexo B.1 de 13.3.
    #[test]
    fn steps_of_example_1_and_b1() {
        let (f, _) = SPEC.parse_query(EJ1);
        let st = steps(&f, Lang::Es).unwrap();
        let get = |w: &str| st.iter().find(|x| x.what.starts_with(w)).unwrap().value;
        assert_eq!(r(get("Desviación estándar"), 1e-6), 0.000207);
        assert_eq!(r(get("Incertidumbre estándar"), 1e-7), 0.0000927);
        assert_eq!(r(get("Incertidumbre relativa"), 1e-5), 0.00951);
        let (f, _) = SPEC.parse_query(B1);
        let st = steps(&f, Lang::Es).unwrap();
        let uc = st.iter().find(|x| x.what.contains("u_c")).unwrap().value;
        let big = st.iter().find(|x| x.what.contains(", U")).unwrap().value;
        assert_eq!(sig(uc, 3).0, 0.0339);
        assert_eq!(sig(big, 1).0, 0.07);
        // Los dos grupos correlacionados se suman antes de elevar al cuadrado (dan cero).
        assert_eq!(
            st.iter()
                .filter(|x| x.what.starts_with("Suma del grupo"))
                .count(),
            2
        );
        // XmR: el promedio y los límites coinciden con el bloque.
        let (f, _) = SPEC.parse_query("?modo=xmr&mf=1.0001%201.0003%200.9999%201.0002");
        let st = steps(&f, Lang::En).unwrap();
        let b = compute(&f, Lang::En).unwrap();
        let up = st.iter().find(|x| x.what == "Upper limit").unwrap().value;
        let shown = b[0].rows.iter().find(|x| x.unit == "Upper limit").unwrap();
        assert_eq!(format!("{:.5}", r(up, 1e-5)), shown.rounded);
    }

    #[test]
    fn impossible_data_are_rejected() {
        let err = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap_err();
        assert_eq!(err("?modo=porrango&w=-0.05&nv=5"), Problem::Negative("w"));
        assert_eq!(
            err("?modo=porrango&w=0.05&nv=5.9"),
            Problem::NotWhole("nv", 2, 25)
        );
        assert_eq!(
            err("?modo=combinada&componentes=1%200.02&k=-2"),
            Problem::NotPositive("k")
        );
        assert!(matches!(
            err("?modo=combinada&componentes=1%200.02%201.2%0A1%200.02%201.8"),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err("?modo=combinada&componentes=1%20-0.02"),
            Problem::Bad(_)
        ));
        assert_eq!(
            err("?modo=rango&mf=1%201.001&rr=0.03%20-0.03&n=5"),
            Problem::Negative("rr")
        );
    }

    /// 13.3 §5.5.5.4, Ej. 1, por rótulos.
    #[test]
    fn example_1_by_labels() {
        let f = crate::modules::by_labels(
            &SPEC,
            "tipoa",
            &[("Valores repetidos", "0.9745 0.9741 0.9746 0.9744 0.9746")],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "u = s / √n"), "0,0000927");
        let f = crate::modules::by_labels(
            &SPEC,
            "porrango",
            &[
                ("Rango de los valores (w)", "0.0005"),
                ("Número de valores", "5"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "u = s / √n"), "0,0000961");
    }

    /// Casos de la revisión de la 0.10.0 en la pantalla: con dos MF (ν = 1) el factor es
    /// t / √n = tan(0,4985·π) / √5 = 94,90097 (antes la t se cortaba en 100); n fuera de 2 a 10, un MF
    /// sin su rango o una prueba de una sola corrida no dan límites.
    #[test]
    fn control_limits_at_the_review_edges() {
        let ok = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap();
        let err = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap_err();
        let b = ok("?modo=rango&mf=1.0000%201.0010&rr=0.03%200.03&n=5");
        assert_eq!(get(&b, "t / √n"), "94,90097");
        assert_eq!(
            err("?modo=rango&mf=1%201.001&rr=0.03%200.03&n=1"),
            Problem::NotWhole("n", 2, 10)
        );
        assert_eq!(
            err("?modo=rango&mf=1%201.001&rr=0.03%200.03&n=11"),
            Problem::NotWhole("n", 2, 10)
        );
        assert!(matches!(
            err("?modo=rango&mf=1%201.001&rr=0.03&n=5"),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err("?modo=corridas&pruebas=1.0001%201.0002%0A1.0003"),
            Problem::Bad(_)
        ));
    }

    #[test]
    fn xmr_by_hand() {
        let (f, _) = SPEC.parse_query("?modo=xmr&mf=1.0000%201.0002%201.0001");
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, "Average MF"), "1.00010");
        assert_eq!(get(&b, "Average moving range"), "0.000150");
    }
}
