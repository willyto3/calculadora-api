//! Pantalla Medición marina: factor de experiencia del buque (API MPMS 17.9, métodos primario y
//! alterno) y fórmula de cuña para OBQ y ROB (API MPMS 17.4, Anexo C y C.3).

use crate::form::Screen;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, Kind, ModForm, Problem, Spec, block, fx, lines, localize_cite, need_nonneg,
    need_pos, numbers, opt_pos, pick, plain, row, step,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms17_4 as wedge;
use api_core::mpms17_9 as vef;

const WEDGE: &[&str] = &["cuna"];
const SIMPLE: &[&str] = &["simple"];
const WEDGES: &[&str] = &["cuna", "simple"];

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

static FIELDS: [Field; 14] = [
    f(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        Kind::Choice(&[
            (
                "primario",
                [
                    "VEF, método primario (17.9)",
                    "VEF, primary method (17.9)",
                    "VEF, método primário (17.9)",
                ],
            ),
            (
                "alterno",
                [
                    "VEF, método alterno de Dixon (17.9)",
                    "VEF, alternate Dixon method (17.9)",
                    "VEF, método alternativo de Dixon (17.9)",
                ],
            ),
            (
                "cuna",
                [
                    "Cuña de OBQ o ROB (17.4)",
                    "OBQ or ROB wedge (17.4)",
                    "Cunha de OBQ ou ROB (17.4)",
                ],
            ),
            (
                "simple",
                [
                    "Cuña, fórmula simplificada (17.4 C.3)",
                    "Wedge, simplified formula (17.4 C.3)",
                    "Cunha, fórmula simplificada (17.4 C.3)",
                ],
            ),
        ]),
        false,
        None,
        &[],
    ),
    f(
        "viajes",
        [
            "Viajes: TCV del buque menos OBQ o ROB, y TCV de tierra",
            "Voyages: vessel TCV less OBQ or ROB, and shore TCV",
            "Viagens: TCV do navio menos OBQ ou ROB, e TCV de terra",
        ],
        Kind::Area,
        false,
        Some([
            "Un renglón por viaje. Si el TCV del buque va sin descontar, escribe el OBQ o el ROB como tercer número y la app lo resta. Solo cargues o solo descargues, en las mismas unidades, hasta 20, sin el viaje actual ni los que la norma rechaza (§5.2 y §6.1).",
            "One line per voyage. If the vessel TCV is not yet reduced, type the OBQ or ROB as a third number and the app deducts it. Only loadings or only discharges, in the same units, up to 20, without the current voyage or those the standard rejects (§5.2 and §6.1).",
            "Uma linha por viagem. Se o TCV do navio não está descontado, digite o OBQ ou o ROB como terceiro número e o app o subtrai. Só carregamentos ou só descargas, nas mesmas unidades, até 20, sem a viagem atual nem as que a norma rejeita (§5.2 e §6.1).",
        ]),
        &["primario"],
    )
    .qty(),
    f(
        "relaciones",
        [
            "Relaciones buque / tierra de cada viaje",
            "Vessel / shore ratio of each voyage",
            "Relações navio / terra de cada viagem",
        ],
        Kind::Area,
        false,
        Some([
            "TCV del buque menos OBQ o ROB, entre el TCV de tierra. Solo cargues o solo descargues, 20 como máximo, separadas por espacios o renglones (F.3).",
            "Vessel TCV less OBQ or ROB, over the shore TCV. Only loadings or only discharges, 20 at most, separated by spaces or lines (F.3).",
            "TCV do navio menos OBQ ou ROB, sobre o TCV de terra. Só carregamentos ou só descargas, 20 no máximo, separadas por espaços ou linhas (F.3).",
        ]),
        &["alterno"],
    ),
    f(
        "trim",
        [
            "Asiento (diferencia de calados)",
            "Trim (draft difference)",
            "Trim (diferença de calados)",
        ],
        Kind::Num,
        false,
        None,
        WEDGES,
    ),
    f(
        "lbp",
        [
            "Eslora entre perpendiculares (LBP)",
            "Length between perpendiculars (LBP)",
            "Comprimento entre perpendiculares (LBP)",
        ],
        Kind::Num,
        false,
        None,
        WEDGES,
    ),
    f(
        "u",
        [
            "Del mamparo de popa al punto de sondeo (U)",
            "Aft bulkhead to sounding point (U)",
            "Da antepara de ré ao ponto de sondagem (U)",
        ],
        Kind::Num,
        false,
        None,
        WEDGE,
    ),
    f(
        "d",
        [
            "Altura de referencia (D)",
            "Reference height (D)",
            "Altura de referência (D)",
        ],
        Kind::Num,
        false,
        None,
        WEDGE,
    ),
    f(
        "s",
        [
            "Sondeo observado (S)",
            "Observed sounding (S)",
            "Sondagem observada (S)",
        ],
        Kind::Num,
        false,
        None,
        WEDGE,
    ),
    f(
        "l",
        [
            "Largo del tanque (L)",
            "Tank length (L)",
            "Comprimento do tanque (L)",
        ],
        Kind::Num,
        false,
        None,
        WEDGE,
    ),
    f(
        "tv",
        [
            "Volumen de la tabla a la altura A / 2 (opcional)",
            "Table volume at height A / 2 (optional)",
            "Volume da tabela na altura A / 2 (opcional)",
        ],
        Kind::Num,
        true,
        Some([
            "Se lee en la tabla del tanque, con el buque a nivel, a la mitad del sondeo ajustado que da la pantalla.",
            "Read it from the tank table, vessel on even keel, at half the adjusted sounding shown here.",
            "Lê-se na tabela do tanque, com o navio nivelado, na metade da sondagem ajustada que a tela mostra.",
        ]),
        WEDGE,
    )
    .qty(),
    f(
        "proa",
        ["Sentido del asiento", "Trim direction", "Sentido do trim"],
        Kind::Choice(&[
            (
                "no",
                [
                    "Por la popa (normal)",
                    "By the stern (normal)",
                    "Pela popa (normal)",
                ],
            ),
            (
                "si",
                [
                    "Por la proa (cuña al revés: se usa L − U)",
                    "By the head (reverse wedge: L − U is used)",
                    "Pela proa (cunha invertida: usa-se L − U)",
                ],
            ),
        ]),
        false,
        None,
        WEDGE,
    ),
    f(
        "a",
        [
            "Sondeo ajustado (A)",
            "Adjusted sounding (A)",
            "Sondagem ajustada (A)",
        ],
        Kind::Num,
        false,
        None,
        SIMPLE,
    ),
    f(
        "w",
        [
            "Ancho del tanque (W)",
            "Tank width (W)",
            "Largura do tanque (W)",
        ],
        Kind::Num,
        false,
        None,
        SIMPLE,
    ),
    f(
        "lt",
        [
            "Largo del tanque (L, opcional)",
            "Tank length (L, optional)",
            "Comprimento do tanque (L, opcional)",
        ],
        Kind::Num,
        true,
        None,
        SIMPLE,
    ),
];

const NOT_ENOUGH: [&str; 3] = [
    "Con menos de 5 viajes que califican no hay VEF (§6.5): prueba el método alterno (§4.2).",
    "With fewer than 5 qualifying voyages there is no VEF (§6.5): try the alternate method (§4.2).",
    "Com menos de 5 viagens qualificadas não há VEF (§6.5): tente o método alternativo (§4.2).",
];

const NOT_ENOUGH_ALTERNATE: [&str; 3] = [
    "Con menos de 5 relaciones no hay VEF (F.2).",
    "With fewer than 5 ratios there is no VEF (F.2).",
    "Com menos de 5 relações não há VEF (F.2).",
];

const NO_WEDGE: [&str; 3] = [
    "El largo de la cuña pasa del tanque: no hay cuña; se usa la corrección por asiento (A.2).",
    "The wedge length exceeds the tank: there is no wedge; use the trim correction (A.2).",
    "O comprimento da cunha passa do tanque: não há cunha; usa-se a correção de trim (A.2).",
];

const LENGTH: [&str; 3] = [
    "Largo de la cuña, A / F",
    "Wedge length, A / F",
    "Comprimento da cunha, A / F",
];

const NO_LIQUID: [&str; 3] = [
    "El sondeo ajustado A no es mayor que cero: no hay cuña que medir. Revisa los datos (C.1).",
    "The adjusted sounding A is not greater than zero: there is no wedge to measure. Check the data (C.1).",
    "A sondagem ajustada A não é maior que zero: não há cunha para medir. Confira os dados (C.1).",
];

/// Un viaje como se escribió: TCV del buque, de tierra y el OBQ o ROB si va aparte.
struct Line {
    vessel: f64,
    shore: f64,
    on_board: Option<f64>,
}

/// Los renglones de los viajes, y los viajes con el OBQ o ROB ya restado (17.9 §3.14 y §3.16).
fn voyages(f: &ModForm, lang: Lang) -> Result<(Vec<Line>, Vec<vef::Voyage>), Problem> {
    let bad = |t: &[&'static str; 3]| Problem::Bad(pick(lang, t).to_string());
    let l: Vec<Line> = lines(f.get("viajes"))?
        .iter()
        .map(|x| match x[..] {
            [vessel, shore] => Ok(Line {
                vessel,
                shore,
                on_board: None,
            }),
            [vessel, shore, q] => Ok(Line {
                vessel,
                shore,
                on_board: Some(q),
            }),
            _ => Err(bad(&[
                "Cada viaje lleva dos números, buque y tierra, y si quieres un tercero, el OBQ o ROB.",
                "Each voyage takes two numbers, vessel and shore, and optionally a third one, the OBQ or ROB.",
                "Cada viagem leva dois números, navio e terra, e se quiser um terceiro, o OBQ ou ROB.",
            ])),
        })
        .collect::<Result<_, _>>()?;
    if l.iter()
        .any(|x| x.on_board.is_some_and(|q| q < 0.0 || q >= x.vessel))
    {
        return Err(bad(&[
            "El tercer número es el OBQ o ROB: no puede ser negativo ni llegar al TCV del buque.",
            "The third number is the OBQ or ROB: it cannot be negative or reach the vessel TCV.",
            "O terceiro número é o OBQ ou ROB: não pode ser negativo nem chegar ao TCV do navio.",
        ]));
    }
    let v = l
        .iter()
        .map(|x| vef::Voyage {
            vessel: x.vessel - x.on_board.unwrap_or(0.0),
            shore: x.shore,
        })
        .collect();
    Ok((l, v))
}

/// Datos de la cuña, con el mensaje de cada problema.
fn wedge_of(f: &ModForm, lang: Lang) -> Result<(wedge::WedgeInput, wedge::Wedge), Problem> {
    let i = wedge::WedgeInput {
        u: need_nonneg(f, "u")?,
        d: need_nonneg(f, "d")?,
        trim: need_pos(f, "trim")?,
        lbp: need_pos(f, "lbp")?,
        s: need_nonneg(f, "s")?,
        l: need_pos(f, "l")?,
        table_volume: opt_pos(f, "tv")?,
        by_head: f.get("proa") == "si",
    };
    let w = wedge::wedge(&i).map_err(|e| {
        Problem::Bad(
            pick(
                lang,
                match e {
                    wedge::WedgeError::Data => &[
                        "El asiento, la eslora y el largo deben ser mayores que cero.",
                        "Trim, length and tank length must be greater than zero.",
                        "O trim, o comprimento e o comprimento do tanque devem ser maiores que zero.",
                    ],
                    wedge::WedgeError::GaugePoint => &[
                        "El punto de sondeo (U) queda fuera del tanque: U no puede pasar de L (C.2).",
                        "The sounding point (U) is outside the tank: U cannot exceed L (C.2).",
                        "O ponto de sondagem (U) fica fora do tanque: U não pode passar de L (C.2).",
                    ],
                    wedge::WedgeError::NoLiquid => &NO_LIQUID,
                },
            )
            .to_string(),
        )
    })?;
    Ok((i, w))
}

/// Datos de la fórmula simplificada: F, A, W y el largo del tanque, si se escribió.
fn simple_of(f: &ModForm, lang: Lang) -> Result<(f64, f64, f64, Option<f64>), Problem> {
    let fq = need_pos(f, "trim")? / need_pos(f, "lbp")?;
    let a = need_nonneg(f, "a")?;
    if a == 0.0 {
        return Err(Problem::Bad(pick(lang, &NO_LIQUID).to_string()));
    }
    Ok((fq, a, need_pos(f, "w")?, opt_pos(f, "lt")?))
}

/// Mensaje de error de VEF, según el modo: viajes (primario) o relaciones (alterno).
fn err(lang: Lang, e: vef::VefError, alternate: bool) -> Problem {
    Problem::Bad(
        pick(
            lang,
            match (e, alternate) {
                (vef::VefError::Count, false) => &[
                    "Hacen falta entre 1 y 20 viajes.",
                    "Between 1 and 20 voyages are needed.",
                    "São precisas entre 1 e 20 viagens.",
                ],
                (vef::VefError::Count, true) => &[
                    "Hacen falta entre 1 y 20 relaciones buque/tierra.",
                    "Between 1 and 20 vessel/shore ratios are needed.",
                    "São precisas entre 1 e 20 relações navio/terra.",
                ],
                (vef::VefError::AllGross, _) => &[
                    "Todos los viajes son de error grueso: relación menor de 0,98000 o mayor de 1,02000 (§3.18). Revisa las unidades.",
                    "Every voyage is a gross error: ratio below 0.98000 or above 1.02000 (§3.18). Check the units.",
                    "Todas as viagens são de erro grosseiro: relação menor que 0,98000 ou maior que 1,02000 (§3.18). Confira as unidades.",
                ],
                (vef::VefError::Value, false) => &[
                    "Las cantidades deben ser mayores que cero.",
                    "Quantities must be greater than zero.",
                    "As quantidades devem ser maiores que zero.",
                ],
                (vef::VefError::Value, true) => &[
                    "Las relaciones deben ser mayores que cero.",
                    "Ratios must be greater than zero.",
                    "As relações devem ser maiores que zero.",
                ],
            },
        )
        .to_string(),
    )
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    match f.get("modo") {
        "alterno" => {
            let x = numbers(f.get("relaciones"))?;
            let a = vef::alternate(&x).map_err(|e| err(lang, e, true))?;
            let mut rows = Vec::new();
            for s in &a.steps {
                rows.push(plain(
                    &format!("Dixon, n = {}", s.n),
                    crate::i18n::n(
                        lang,
                        format!(
                            "{:.3} / {:.3} ({} {:.3})",
                            s.low,
                            s.high,
                            pick(lang, &["crítico", "critical", "crítico"]),
                            s.critical
                        ),
                    ),
                ));
            }
            rows.push(plain(
                pick(
                    lang,
                    &[
                        "Relaciones que salen",
                        "Ratios removed",
                        "Relações que saem",
                    ],
                ),
                if a.deleted.is_empty() {
                    "—".to_string()
                } else {
                    a.deleted
                        .iter()
                        .map(|d| crate::i18n::n(lang, format!("{d:.5}")))
                        .collect::<Vec<_>>()
                        .join(", ")
                },
            ));
            rows.push(plain(
                pick(
                    lang,
                    &["Relaciones que quedan", "Ratios kept", "Relações que ficam"],
                ),
                a.kept.len().to_string(),
            ));
            let mut b = block(
                lang,
                &[
                    "VEF, método alterno",
                    "VEF, alternate method",
                    "VEF, método alternativo",
                ],
                rows,
            );
            match a.vef {
                Some(v) => {
                    let mean = a.kept.iter().sum::<f64>() / a.kept.len() as f64;
                    b.rows.push(row(lang, "VEF", v, 4, mean, 7));
                }
                None => b.notes.push(pick(lang, &NOT_ENOUGH_ALTERNATE).to_string()),
            }
            Ok(vec![b])
        }
        "cuna" => {
            let (_, w) = wedge_of(f, lang)?;
            let mut b = block(
                lang,
                &["Cuña (Anexo C)", "Wedge (Annex C)", "Cunha (Anexo C)"],
                vec![
                    row(lang, "F", r(w.f, 1e-5), 5, w.f, 8),
                    row(
                        lang,
                        pick(
                            lang,
                            &[
                                "Sondeo ajustado, A",
                                "Adjusted sounding, A",
                                "Sondagem ajustada, A",
                            ],
                        ),
                        r(w.a, 0.001),
                        3,
                        w.a,
                        6,
                    ),
                    row(
                        lang,
                        pick(lang, &LENGTH),
                        r(w.length, 0.001),
                        3,
                        w.length,
                        6,
                    ),
                    row(
                        lang,
                        pick(
                            lang,
                            &[
                                "Altura para la tabla, A / 2",
                                "Height for the table, A / 2",
                                "Altura para a tabela, A / 2",
                            ],
                        ),
                        r(w.half_a, 0.001),
                        3,
                        w.half_a,
                        6,
                    ),
                ],
            );
            if !w.is_wedge {
                b.notes.push(pick(lang, &NO_WEDGE).to_string());
            } else if let Some(v) = w.volume {
                b.rows.push(row(
                    lang,
                    pick(
                        lang,
                        &[
                            "Volumen de la cuña (unidades de la tabla)",
                            "Wedge volume (table units)",
                            "Volume da cunha (unidades da tabela)",
                        ],
                    ),
                    r(v, 0.01),
                    2,
                    v,
                    5,
                ));
            } else {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "Para el volumen, escribe el de la tabla a la altura A / 2.",
                            "For the volume, enter the table volume at height A / 2.",
                            "Para o volume, escreva o da tabela na altura A / 2.",
                        ],
                    )
                    .to_string(),
                );
            }
            if w.dry && w.is_wedge {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "Con sondeo 0 el punto está seco: esta cuña es un tope, no una medida. Sondea en otro punto (C.1 c).",
                            "With a zero sounding the point is dry: this wedge is an upper limit, not a measurement. Gauge at another point (C.1 c).",
                            "Com sondagem 0 o ponto está seco: esta cunha é um teto, não uma medida. Sonde em outro ponto (C.1 c).",
                        ],
                    )
                    .to_string(),
                );
            }
            Ok(vec![b])
        }
        "simple" => {
            let (fq, a, w, l) = simple_of(f, lang)?;
            let length = a / fq;
            let mut b = block(
                lang,
                &[
                    "Cuña, fórmula simplificada (C.3)",
                    "Wedge, simplified formula (C.3)",
                    "Cunha, fórmula simplificada (C.3)",
                ],
                vec![
                    row(lang, "F", r(fq, 1e-5), 5, fq, 8),
                    row(lang, pick(lang, &LENGTH), r(length, 0.001), 3, length, 6),
                ],
            );
            if l.is_some_and(|l| !wedge::is_wedge(a, fq, l)) {
                b.notes.push(pick(lang, &NO_WEDGE).to_string());
                return Ok(vec![b]);
            }
            let v = wedge::wedge_simplified(a, w, fq);
            b.rows.push(row(
                lang,
                pick(
                    lang,
                    &[
                        "Volumen (unidades medidas al cubo)",
                        "Volume (measured units cubed)",
                        "Volume (unidades medidas ao cubo)",
                    ],
                ),
                r(v, 0.001),
                3,
                v,
                6,
            ));
            if l.is_none() {
                b.notes.push(
                    pick(
                        lang,
                        &[
                            "Vale solo si A / F no pasa del largo del tanque (C.2.2).",
                            "Valid only if A / F does not exceed the tank length (C.2.2).",
                            "Vale só se A / F não passa do comprimento do tanque (C.2.2).",
                        ],
                    )
                    .to_string(),
                );
            }
            Ok(vec![b])
        }
        _ => {
            let (_, v) = voyages(f, lang)?;
            let p = vef::primary(&v).map_err(|e| err(lang, e, false))?;
            let q = p.qualifies.iter().filter(|x| **x).count();
            let mut b = block(
                lang,
                &[
                    "VEF, método primario",
                    "VEF, primary method",
                    "VEF, método primário",
                ],
                vec![
                    row(
                        lang,
                        pick(lang, &["Relación media", "Mean ratio", "Relação média"]),
                        p.mean,
                        5,
                        p.mean_raw,
                        7,
                    ),
                    row(
                        lang,
                        pick(
                            lang,
                            &[
                                "Límite inferior (−0,30 %)",
                                "Lower limit (−0.30 %)",
                                "Limite inferior (−0,30 %)",
                            ],
                        ),
                        p.low,
                        5,
                        p.mean * 0.997,
                        7,
                    ),
                    row(
                        lang,
                        pick(
                            lang,
                            &[
                                "Límite superior (+0,30 %)",
                                "Upper limit (+0.30 %)",
                                "Limite superior (+0,30 %)",
                            ],
                        ),
                        p.high,
                        5,
                        p.mean * 1.003,
                        7,
                    ),
                    plain(
                        pick(
                            lang,
                            &[
                                "Viajes que califican",
                                "Qualifying voyages",
                                "Viagens qualificadas",
                            ],
                        ),
                        format!("{q} / {}", v.len()),
                    ),
                ],
            );
            match p.vef.zip(p.vef_raw) {
                Some((x, raw)) => b.rows.push(row(lang, "VEF", x, 4, raw, 7)),
                None => b.notes.push(pick(lang, &NOT_ENOUGH).to_string()),
            }
            let list = |used: &dyn Fn(usize) -> bool| -> String {
                p.ratios
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| used(*i))
                    .map(|(i, x)| {
                        format!("{} ({})", i + 1, crate::i18n::n(lang, format!("{x:.5}")))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let gross = list(&|i| p.rejected[i]);
            if !gross.is_empty() {
                b.notes.push(format!(
                    "{}: {gross}.",
                    pick(
                        lang,
                        &[
                            "Rechazados por error grueso, fuera de la media (§3.18 y §5.2 a)",
                            "Rejected as gross errors, left out of the mean (§3.18 and §5.2 a)",
                            "Rejeitadas por erro grosseiro, fora da média (§3.18 e §5.2 a)",
                        ]
                    )
                ));
            }
            let out = list(&|i| !p.rejected[i] && !p.qualifies[i]);
            if !out.is_empty() {
                b.notes.push(format!(
                    "{}: {out}.",
                    pick(
                        lang,
                        &["Fuera de la banda", "Outside the band", "Fora da faixa"]
                    ),
                ));
            }
            Ok(vec![b])
        }
    }
}

/// Pasos de cada modo, sin ecuaciones, con los mismos valores de la pantalla. Se omiten si el
/// cálculo no sale.
fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    compute(f, lang).ok()?;
    let mut out = Vec::new();
    let txt = |k: &str| crate::i18n::n(lang, f.get(k).trim());
    match f.get("modo") {
        "alterno" => {
            let x = numbers(f.get("relaciones")).ok()?;
            let a = vef::alternate(&x).ok()?;
            let sec = localize_cite(lang, "MPMS 17.9 Anexo F");
            for d in &a.steps {
                let worst = d.low.max(d.high);
                out.push(step(
                    &format!(
                        "{}, n = {}",
                        pick(
                            lang,
                            &[
                                "Prueba de Dixon al 90 %",
                                "Dixon test at 90 %",
                                "Teste de Dixon a 90 %"
                            ]
                        ),
                        d.n
                    ),
                    &sec,
                    format!(
                        "{} {} / {}; {} {}",
                        pick(
                            lang,
                            &[
                                "cociente bajo y alto",
                                "low and high ratio",
                                "quociente baixo e alto"
                            ]
                        ),
                        fx(lang, d.low, 3),
                        fx(lang, d.high, 3),
                        pick(lang, &["crítico", "critical", "crítico"]),
                        fx(lang, d.critical, 3)
                    ),
                    worst,
                    3,
                    "",
                ));
            }
            let v = a.vef?;
            let mean = a.kept.iter().sum::<f64>() / a.kept.len() as f64;
            out.push(step(
                pick(
                    lang,
                    &[
                        "Promedio de las relaciones que quedan",
                        "Mean of the ratios kept",
                        "Média das relações que ficam",
                    ],
                ),
                &sec,
                format!(
                    "{} {}",
                    a.kept.len(),
                    pick(lang, &["relaciones", "ratios", "relações"])
                ),
                mean,
                7,
                "",
            ));
            out.push(step(
                "VEF",
                &sec,
                format!(
                    "{} {}",
                    pick(
                        lang,
                        &[
                            "promedio a 5 decimales",
                            "mean to 5 decimals",
                            "média com 5 decimais"
                        ]
                    ),
                    fx(lang, r(mean, 1e-5), 5)
                ),
                v,
                4,
                "",
            ));
        }
        "cuna" => {
            let (i, w) = wedge_of(f, lang).ok()?;
            let sec = |x: &str| localize_cite(lang, x);
            out.push(step(
                pick(
                    lang,
                    &[
                        "Factor del asiento, F",
                        "Trim factor, F",
                        "Fator do trim, F",
                    ],
                ),
                &sec("MPMS 17.4 Anexo C.2.1"),
                format!(
                    "{} {}; LBP {}",
                    pick(lang, &["asiento", "trim", "trim"]),
                    txt("trim"),
                    txt("lbp")
                ),
                w.f,
                8,
                "",
            ));
            let u_used = if i.by_head { i.l - i.u } else { i.u };
            out.push(step(
                pick(
                    lang,
                    if i.by_head {
                        &[
                            "Sondeo ajustado en el mamparo de proa, A",
                            "Adjusted sounding at the forward bulkhead, A",
                            "Sondagem ajustada na antepara de vante, A",
                        ]
                    } else {
                        &[
                            "Sondeo ajustado en el mamparo de popa, A",
                            "Adjusted sounding at the aft bulkhead, A",
                            "Sondagem ajustada na antepara de ré, A",
                        ]
                    },
                ),
                &sec("MPMS 17.4 Anexo C.2.1"),
                format!(
                    "U = {}{}; D = {}; S = {}; F = {}",
                    crate::i18n::n(lang, format!("{}", r(u_used, 1e-6))),
                    if i.by_head {
                        pick(
                            lang,
                            &[
                                " (por la proa: L − U)",
                                " (by the head: L − U)",
                                " (pela proa: L − U)",
                            ],
                        )
                    } else {
                        ""
                    },
                    txt("d"),
                    txt("s"),
                    fx(lang, w.f, 8)
                ),
                w.a,
                6,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &["Largo de la cuña", "Wedge length", "Comprimento da cunha"],
                ),
                &sec("MPMS 17.4 Anexo C.2.2"),
                format!(
                    "A = {}; F = {}; L = {}",
                    fx(lang, w.a, 6),
                    fx(lang, w.f, 8),
                    txt("l")
                ),
                w.length,
                6,
                "",
            ));
            out.push(step(
                pick(
                    lang,
                    &[
                        "Altura para leer la tabla",
                        "Height to read the table",
                        "Altura para ler a tabela",
                    ],
                ),
                &sec("MPMS 17.4 Anexo C.2.2"),
                format!("A = {}", fx(lang, w.a, 6)),
                w.half_a,
                6,
                "",
            ));
            if let Some(v) = w.volume {
                out.push(step(
                    pick(
                        lang,
                        &["Volumen de la cuña", "Wedge volume", "Volume da cunha"],
                    ),
                    &sec("MPMS 17.4 Anexo C.2.2 y §7"),
                    format!(
                        "{} {}; A = {}; L = {}; F = {}",
                        pick(
                            lang,
                            &["tabla a A / 2:", "table at A / 2:", "tabela em A / 2:"]
                        ),
                        txt("tv"),
                        fx(lang, w.a, 6),
                        txt("l"),
                        fx(lang, w.f, 8)
                    ),
                    v,
                    5,
                    "",
                ));
            }
        }
        "simple" => {
            let (fq, a, w, l) = simple_of(f, lang).ok()?;
            let sec = localize_cite(lang, "MPMS 17.4 Anexo C.3");
            out.push(step(
                pick(
                    lang,
                    &[
                        "Factor del asiento, F",
                        "Trim factor, F",
                        "Fator do trim, F",
                    ],
                ),
                &sec,
                format!(
                    "{} {}; LBP {}",
                    pick(lang, &["asiento", "trim", "trim"]),
                    txt("trim"),
                    txt("lbp")
                ),
                fq,
                8,
                "",
            ));
            out.push(step(
                pick(lang, &LENGTH),
                &localize_cite(lang, "MPMS 17.4 Anexo C.2.2"),
                format!("A = {}; F = {}", txt("a"), fx(lang, fq, 8)),
                a / fq,
                6,
                "",
            ));
            if l.is_some_and(|l| !wedge::is_wedge(a, fq, l)) {
                return Some(out);
            }
            out.push(step(
                pick(
                    lang,
                    &[
                        "Volumen con la fórmula simplificada",
                        "Volume with the simplified formula",
                        "Volume com a fórmula simplificada",
                    ],
                ),
                &sec,
                format!(
                    "A = {}; W = {}; F = {}",
                    txt("a"),
                    txt("w"),
                    fx(lang, fq, 8)
                ),
                wedge::wedge_simplified(a, w, fq),
                6,
                "",
            ));
        }
        _ => {
            let (l, v) = voyages(f, lang).ok()?;
            let p = vef::primary(&v).ok()?;
            let sec = localize_cite(lang, "MPMS 17.9 §6 y Anexo A");
            for (i, (x, typed)) in v.iter().zip(&l).enumerate() {
                out.push(step(
                    &format!(
                        "{} {}",
                        pick(
                            lang,
                            &[
                                "Relación buque / tierra, viaje",
                                "Vessel / shore ratio, voyage",
                                "Relação navio / terra, viagem"
                            ]
                        ),
                        i + 1
                    ),
                    &sec,
                    format!(
                        "{} {}{}; {} {}{}",
                        pick(lang, &["buque", "vessel", "navio"]),
                        crate::i18n::n(lang, format!("{}", typed.vessel)),
                        typed
                            .on_board
                            .map(|q| crate::i18n::n(lang, format!(" − {q} (OBQ / ROB)")))
                            .unwrap_or_default(),
                        pick(lang, &["tierra", "shore", "terra"]),
                        crate::i18n::n(lang, format!("{}", x.shore)),
                        if p.qualifies[i] {
                            ""
                        } else if p.rejected[i] {
                            pick(
                                lang,
                                &[
                                    " (rechazado por error grueso)",
                                    " (rejected as a gross error)",
                                    " (rejeitada por erro grosseiro)",
                                ],
                            )
                        } else {
                            pick(
                                lang,
                                &[
                                    " (fuera de la banda)",
                                    " (outside the band)",
                                    " (fora da faixa)",
                                ],
                            )
                        }
                    ),
                    x.vessel / x.shore,
                    7,
                    "",
                ));
            }
            out.push(step(
                pick(lang, &["Relación media", "Mean ratio", "Relação média"]),
                &sec,
                format!(
                    "{} {}",
                    p.rejected.iter().filter(|x| !**x).count(),
                    pick(
                        lang,
                        &[
                            "viajes: suma del buque entre suma de tierra",
                            "voyages: vessel sum over shore sum",
                            "viagens: soma do navio sobre soma da terra"
                        ]
                    )
                ),
                p.mean_raw,
                7,
                "",
            ));
            for (name, x) in [
                (
                    pick(
                        lang,
                        &[
                            "Límite inferior (−0,30 %)",
                            "Lower limit (−0.30 %)",
                            "Limite inferior (−0,30 %)",
                        ],
                    ),
                    p.mean * 0.997,
                ),
                (
                    pick(
                        lang,
                        &[
                            "Límite superior (+0,30 %)",
                            "Upper limit (+0.30 %)",
                            "Limite superior (+0,30 %)",
                        ],
                    ),
                    p.mean * 1.003,
                ),
            ] {
                out.push(step(
                    name,
                    &sec,
                    format!(
                        "{} {}",
                        pick(lang, &["media", "mean", "média"]),
                        fx(lang, p.mean, 5)
                    ),
                    x,
                    7,
                    "",
                ));
            }
            if let Some(raw) = p.vef_raw {
                out.push(step(
                    "VEF",
                    &sec,
                    format!(
                        "{} {}",
                        p.qualifies.iter().filter(|q| **q).count(),
                        pick(
                            lang,
                            &[
                                "viajes que califican",
                                "qualifying voyages",
                                "viagens qualificadas"
                            ]
                        )
                    ),
                    raw,
                    7,
                    "",
                ));
            }
        }
    }
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    match f.get("modo") {
        "alterno" => "API MPMS 17.9 (2019) Anexo F".to_string(),
        "cuna" => "API MPMS 17.4 (2016) Anexo C y §7".to_string(),
        "simple" => "API MPMS 17.4 (2016) Anexo C.3".to_string(),
        _ => "API MPMS 17.9 (2019) §6 y Anexo A".to_string(),
    }
}

pub static SPEC: Spec = Spec {
    screen: Screen::Marine,
    title: ["Medición marina", "Marine measurement", "Medição marítima"],
    intro: [
        "Factor de experiencia del buque con los viajes anteriores, y cuña de lo que queda a bordo cuando el líquido no llega al mamparo de proa.",
        "Vessel experience factor from past voyages, and the wedge of what remains on board when the liquid does not reach the forward bulkhead.",
        "Fator de experiência do navio com as viagens anteriores, e cunha do que fica a bordo quando o líquido não chega à antepara de vante.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[("modo", "primario"), ("proa", "no")],
    steps,
};

/// API MPMS 17.9 Anexo A: 15 viajes no rechazados.
#[cfg(test)]
pub const ANEXO_A: &str = "?pantalla=marina&modo=primario&viajes=684312%20684300%0A603640%20602180%0A666522%20668232%0A600130%20600501%0A714018%20715061%0A670829%20673712%0A673243%20673945%0A586275%20586654%0A597724%20598473%0A679929%20680845%0A650037%20650953%0A627632%20627944%0A550006%20550335%0A645973%20648815%0A457701%20458477";
/// API MPMS 17.4 A.3.1 (m y bbl).
#[cfg(test)]
pub const A31: &str =
    "?pantalla=marina&modo=cuna&u=4.90&d=20.18&trim=5.30&lbp=220&s=0.19&l=35.35&tv=379.68";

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

    /// Pasos del Anexo A y del Anexo F de 17.9 y de A.3.1 de 17.4.
    #[test]
    fn steps_of_annexes() {
        let (f, _) = SPEC.parse_query(ANEXO_A);
        let st = steps(&f, Lang::Es).unwrap();
        let vef = st.iter().find(|x| x.what == "VEF").unwrap().value;
        assert_eq!(r(vef, 1e-4), 0.9986);
        let mean = st
            .iter()
            .find(|x| x.what == "Relación media")
            .unwrap()
            .value;
        assert_eq!(r(mean, 1e-5), 0.99868);
        assert_eq!(
            st.iter()
                .filter(|x| x.data.contains("fuera de la banda"))
                .count(),
            2
        );
        let (f, _) = SPEC.parse_query("?modo=alterno&relaciones=0.99986%201.01207%201.00105%201.00278%201.00225%201.00548%201.00086%200.99906%200.99755%200.99858");
        let st = steps(&f, Lang::En).unwrap();
        assert_eq!(st.last().unwrap().value, 1.0008);
        let (f, _) = SPEC.parse_query(A31);
        let st = steps(&f, Lang::Es).unwrap();
        assert_eq!(r(st.last().unwrap().value, 0.01), 132.12);
    }

    #[test]
    fn annex_a_primary() {
        let (f, p) = SPEC.parse_query(ANEXO_A);
        assert!(p.is_empty(), "{p:?}");
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Relación media"), "0,99868");
        assert_eq!(get(&b, "Viajes que califican"), "13 / 15");
        assert_eq!(get(&b, "VEF"), "0,9986");
    }

    #[test]
    fn annex_f_alternate() {
        let (f, _) = SPEC.parse_query("?modo=alterno&relaciones=0.99986%201.01207%201.00105%201.00278%201.00225%201.00548%201.00086%200.99906%200.99755%200.99858");
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, "VEF"), "1.0008");
        assert_eq!(get(&b, "Ratios removed"), "1.01207");
    }

    /// A.3.1 escrito siguiendo los rótulos de la pantalla con los nombres de la norma (Anexo C,
    /// C.2.1): U = del mamparo de popa al punto de sondeo, D = altura de referencia, S = sondeo
    /// observado. Con los rótulos cruzados daba 0,77 bbl.
    #[test]
    fn wedge_a31_by_labels() {
        let f = crate::modules::by_labels(
            &SPEC,
            "cuna",
            &[
                ("mamparo de popa al punto de sondeo", "4.90"),
                ("Altura de referencia", "20.18"),
                ("Sondeo observado", "0.19"),
                ("Asiento (diferencia", "5.30"),
                ("Eslora", "220"),
                ("Largo del tanque", "35.35"),
                ("Volumen de la tabla", "379.68"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Sondeo ajustado, A"), "0,296");
        assert_eq!(
            get(&b, "Volumen de la cuña (unidades de la tabla)"),
            "132,12"
        );
        // La letra de la norma va en el rótulo de su clave, en los tres idiomas.
        for (key, letter) in [("u", "(U)"), ("d", "(D)"), ("s", "(S)"), ("l", "(L)")] {
            let x = FIELDS.iter().find(|x| x.key == key).unwrap();
            assert!(x.label.iter().all(|t| t.contains(letter)), "{key}");
            assert!(!x.optional, "{key} es obligatorio");
        }
        // El sondeo no es opcional y no puede ser negativo.
        let mut g = f.clone();
        g.set("s", String::new());
        assert_eq!(compute(&g, Lang::Es), Err(Problem::Missing("s")));
        g.set("s", "-0.1".into());
        assert_eq!(compute(&g, Lang::Es), Err(Problem::Negative("s")));
    }

    #[test]
    fn wedge_a31_and_c3() {
        let (f, p) = SPEC.parse_query(A31);
        assert!(p.is_empty(), "{p:?}");
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Sondeo ajustado, A"), "0,296");
        assert_eq!(
            get(&b, "Volumen de la cuña (unidades de la tabla)"),
            "132,12"
        );
        let (f, _) = SPEC.parse_query("?modo=simple&trim=4&lbp=230&a=0.05&w=8");
        let b = compute(&f, Lang::En).unwrap();
        assert_eq!(get(&b, "Volume (measured units cubed)"), "0.575");
    }

    /// Anexo A con la columna «Sailing TCV» y el OBQ aparte: el mismo VEF que con el TCV ya
    /// descontado (antes, con el TCV de zarpe a secas, salía 0,9988 sin aviso).
    #[test]
    fn annex_a_with_obq_in_a_third_column() {
        let three = "684436 684300 124\n603640 602180 0\n666623 668232 101\n600150 600501 20\n714083 715061 65\n670893 673712 64\n673499 673945 256\n586302 586654 27\n597876 598473 152\n679994 680845 65\n650112 650953 75\n627714 627944 82\n550042 550335 36\n645973 648815 0\n457716 458477 15";
        let (two, _) = SPEC.parse_query(ANEXO_A);
        let mut f = two.clone();
        f.set("viajes", three.into());
        assert_eq!(compute(&f, Lang::Es), compute(&two, Lang::Es));
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "VEF"), "0,9986");
        // Los renglones de dos y de tres números se mezclan.
        f.set("viajes", three.replace(" 0\n", "\n"));
        assert_eq!(get(&compute(&f, Lang::Es).unwrap(), "VEF"), "0,9986");
        let st = steps(&f, Lang::Es).unwrap();
        assert_eq!(st[0].data, "buque 684436 − 124 (OBQ / ROB); tierra 684300");
        for bad in ["100 100 -1", "100 100 100", "100", "1 2 3 4"] {
            f.set("viajes", bad.into());
            assert!(
                matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))),
                "{bad}"
            );
        }
        // El rótulo y la ayuda lo dicen en los tres idiomas.
        for key in ["viajes", "relaciones"] {
            let x = FIELDS.iter().find(|x| x.key == key).unwrap();
            for t in x.hint.unwrap() {
                assert!(t.contains("OBQ"), "{key}");
            }
        }
        assert!(FIELDS[1].label.iter().all(|t| t.contains("OBQ")));
    }

    /// Anexo A más un viaje de 1,02500: se rechaza y el VEF no cambia (antes daba 0,9992).
    #[test]
    fn gross_error_voyage_is_listed_as_rejected() {
        let (f, _) = SPEC.parse_query(&format!("{ANEXO_A}%0A666250%20650000"));
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "VEF"), "0,9986");
        assert_eq!(get(&b, "Relación media"), "0,99868");
        assert_eq!(
            b[0].notes[0],
            "Rechazados por error grueso, fuera de la media (§3.18 y §5.2 a): 16 (1,02500)."
        );
        let raw = b[0].rows.iter().find(|r| r.unit == "VEF").unwrap();
        assert_eq!(raw.raw, "0,9986445");
        let st = steps(&f, Lang::Es).unwrap();
        assert!(st[15].data.contains("rechazado"));
        assert!(st[16].data.starts_with("15 viajes"));
        let mut g = f.clone();
        g.set("viajes", "684 436\n12 7".into());
        assert!(matches!(compute(&g, Lang::En), Err(Problem::Bad(_))));
    }

    /// Donde no hay cuña no sale volumen, por la popa ni por la proa, y con el punto seco avisa.
    #[test]
    fn no_wedge_no_volume() {
        let run = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es);
        for q in [
            "?modo=cuna&u=50&d=20&trim=5&lbp=220&s=0.1&l=30&tv=100",
            "?modo=cuna&u=50&d=20&trim=5&lbp=220&s=0.1&l=30&tv=100&proa=si",
            "?modo=cuna&u=0.5&d=25&trim=6&lbp=200&s=0&l=30&tv=100",
            "?modo=cuna&u=29.5&d=25&trim=6&lbp=200&s=0&l=30&tv=100&proa=si",
            "?modo=simple&trim=4&lbp=230&a=0&w=8",
        ] {
            assert!(matches!(run(q), Err(Problem::Bad(_))), "{q}");
        }
        for proa in ["", "&proa=si"] {
            let q =
                format!("?modo=cuna&u=17.675&d=20.18&trim=5.3&lbp=220&s=0&l=35.35&tv=100{proa}");
            let b = run(&q).unwrap();
            assert!(b[0].notes[0].contains("sondeo 0"), "{q}");
        }
        let b = run(A31).unwrap();
        assert!(b[0].notes.is_empty());
        // Por la proa, el paso nombra el mamparo de proa (A.3.2).
        let (f, _) = SPEC.parse_query(&format!("{A31}&proa=si"));
        assert!(steps(&f, Lang::Es).unwrap()[1].what.contains("de proa"));
    }

    /// Fórmula simplificada: muestra A / F y, con el largo del tanque, comprueba que haya cuña.
    #[test]
    fn simplified_wedge_checks_the_length() {
        let run = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap();
        let b = run("?modo=simple&trim=4&lbp=230&a=5&w=8");
        assert_eq!(get(&b, LENGTH[0]), "287,500");
        assert_eq!(b[0].notes.len(), 1);
        let b = run("?modo=simple&trim=4&lbp=230&a=5&w=8&lt=30");
        assert_eq!(b[0].rows.len(), 2);
        assert_eq!(b[0].notes, [NO_WEDGE[0]]);
        let b = run("?modo=simple&trim=4&lbp=230&a=0.05&w=8&lt=30");
        assert_eq!(get(&b, "Volumen (unidades medidas al cubo)"), "0,575");
        assert!(b[0].notes.is_empty());
    }

    /// Con menos de 5, cada método cita su sección.
    #[test]
    fn too_few_voyages_cite_their_section() {
        let note = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap()[0].notes[0].clone();
        assert!(note("?modo=alterno&relaciones=1%201.001").contains("F.2"));
        assert!(note("?modo=primario&viajes=100%20100").contains("§4.2"));
    }
}
