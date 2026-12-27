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
    }
}

static FIELDS: [Field; 13] = [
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
            "Viajes: TCV del buque y de tierra por renglón",
            "Voyages: vessel and shore TCV per line",
            "Viagens: TCV do navio e de terra por linha",
        ],
        Kind::Area,
        false,
        Some([
            "Los viajes no rechazados, sin el viaje actual, 20 como máximo, en las mismas unidades.",
            "The non-rejected voyages, without the current one, 20 at most, in the same units.",
            "As viagens não rejeitadas, sem a atual, 20 no máximo, nas mesmas unidades.",
        ]),
        &["primario"],
    ),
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
            "Separadas por espacios o renglones, 20 como máximo.",
            "Separated by spaces or lines, 20 at most.",
            "Separadas por espaços ou linhas, 20 no máximo.",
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
    ),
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
];

const NOT_ENOUGH: [&str; 3] = [
    "Con menos de 5 viajes que califican no hay VEF (§6.5).",
    "With fewer than 5 qualifying voyages there is no VEF (§6.5).",
    "Com menos de 5 viagens qualificadas não há VEF (§6.5).",
];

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
                None => b.notes.push(pick(lang, &NOT_ENOUGH).to_string()),
            }
            Ok(vec![b])
        }
        "cuna" => {
            let w = wedge::wedge(&wedge::WedgeInput {
                u: need_nonneg(f, "u")?,
                d: need_nonneg(f, "d")?,
                trim: need_pos(f, "trim")?,
                lbp: need_pos(f, "lbp")?,
                s: need_nonneg(f, "s")?,
                l: need_pos(f, "l")?,
                table_volume: opt_pos(f, "tv")?,
                by_head: f.get("proa") == "si",
            })
            .ok_or_else(|| Problem::Bad(pick(lang, &["El asiento, la eslora y el largo deben ser mayores que cero.", "Trim, length and tank length must be greater than zero.", "O trim, o comprimento e o comprimento do tanque devem ser maiores que zero."]).to_string()))?;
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
                        pick(
                            lang,
                            &[
                                "Largo de la cuña, A / F",
                                "Wedge length, A / F",
                                "Comprimento da cunha, A / F",
                            ],
                        ),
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
                b.notes.push(pick(lang, &[
                    "El largo de la cuña pasa del tanque: no hay cuña; se usa la corrección por asiento (A.2).",
                    "The wedge length exceeds the tank: there is no wedge; use the trim correction (A.2).",
                    "O comprimento da cunha passa do tanque: não há cunha; usa-se a correção de trim (A.2).",
                ]).to_string());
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
                            "Para el volumen, escriba el de la tabla a la altura A / 2.",
                            "For the volume, enter the table volume at height A / 2.",
                            "Para o volume, escreva o da tabela na altura A / 2.",
                        ],
                    )
                    .to_string(),
                );
            }
            Ok(vec![b])
        }
        "simple" => {
            let trim = need_pos(f, "trim")?;
            let lbp = need_pos(f, "lbp")?;
            if trim <= 0.0 || lbp <= 0.0 {
                return Err(Problem::Bad(
                    pick(
                        lang,
                        &[
                            "El asiento y la eslora deben ser mayores que cero.",
                            "Trim and length must be greater than zero.",
                            "O trim e o comprimento devem ser maiores que zero.",
                        ],
                    )
                    .to_string(),
                ));
            }
            let fq = trim / lbp;
            let v = wedge::wedge_simplified(need_nonneg(f, "a")?, need_pos(f, "w")?, fq);
            Ok(vec![block(
                lang,
                &[
                    "Cuña, fórmula simplificada (C.3)",
                    "Wedge, simplified formula (C.3)",
                    "Cunha, fórmula simplificada (C.3)",
                ],
                vec![
                    row(lang, "F", r(fq, 1e-5), 5, fq, 8),
                    row(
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
                    ),
                ],
            )])
        }
        _ => {
            let l = lines(f.get("viajes"))?;
            if l.iter().any(|x| x.len() != 2) {
                return Err(Problem::Bad(
                    pick(
                        lang,
                        &[
                            "Cada viaje lleva dos números: buque y tierra.",
                            "Each voyage takes two numbers: vessel and shore.",
                            "Cada viagem leva dois números: navio e terra.",
                        ],
                    )
                    .to_string(),
                ));
            }
            let v: Vec<vef::Voyage> = l
                .iter()
                .map(|x| vef::Voyage {
                    vessel: x[0],
                    shore: x[1],
                })
                .collect();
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
                        p.mean,
                        5,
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
                        p.low,
                        5,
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
                        p.high,
                        5,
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
            match p.vef {
                Some(x) => b.rows.push(row(lang, "VEF", x, 4, x, 4)),
                None => b.notes.push(pick(lang, &NOT_ENOUGH).to_string()),
            }
            let out: Vec<String> = p
                .ratios
                .iter()
                .zip(&p.qualifies)
                .enumerate()
                .filter(|(_, (_, q))| !**q)
                .map(|(i, (x, _))| {
                    format!("{} ({})", i + 1, crate::i18n::n(lang, format!("{x:.5}")))
                })
                .collect();
            if !out.is_empty() {
                b.notes.push(format!(
                    "{}: {}.",
                    pick(
                        lang,
                        &["Fuera de la banda", "Outside the band", "Fora da faixa"]
                    ),
                    out.join(", ")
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
            let i = wedge::WedgeInput {
                u: need_nonneg(f, "u").ok()?,
                d: need_nonneg(f, "d").ok()?,
                trim: need_pos(f, "trim").ok()?,
                lbp: need_pos(f, "lbp").ok()?,
                s: need_nonneg(f, "s").ok()?,
                l: need_pos(f, "l").ok()?,
                table_volume: opt_pos(f, "tv").ok()?,
                by_head: f.get("proa") == "si",
            };
            let w = wedge::wedge(&i)?;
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
                    &[
                        "Sondeo ajustado en el mamparo de popa, A",
                        "Adjusted sounding at the aft bulkhead, A",
                        "Sondagem ajustada na antepara de ré, A",
                    ],
                ),
                &sec("MPMS 17.4 Anexo C.2.1"),
                format!(
                    "U = {}{}; D = {}; S = {}; F = {}",
                    crate::i18n::n(lang, format!("{u_used}")),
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
            let trim = need_pos(f, "trim").ok()?;
            let lbp = need_pos(f, "lbp").ok()?;
            let fq = trim / lbp;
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
                wedge::wedge_simplified(need_nonneg(f, "a").ok()?, need_pos(f, "w").ok()?, fq),
                6,
                "",
            ));
        }
        _ => {
            let l = lines(f.get("viajes")).ok()?;
            let v: Vec<vef::Voyage> = l
                .iter()
                .map(|x| vef::Voyage {
                    vessel: x[0],
                    shore: x[1],
                })
                .collect();
            let p = vef::primary(&v).ok()?;
            let sec = localize_cite(lang, "MPMS 17.9 §6 y Anexo A");
            for (i, (x, q)) in v.iter().zip(&p.qualifies).enumerate() {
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
                        "{} {}; {} {}{}",
                        pick(lang, &["buque", "vessel", "navio"]),
                        crate::i18n::n(lang, format!("{}", x.vessel)),
                        pick(lang, &["tierra", "shore", "terra"]),
                        crate::i18n::n(lang, format!("{}", x.shore)),
                        if *q {
                            ""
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
            let sv: f64 = v.iter().map(|x| x.vessel).sum();
            let ss: f64 = v.iter().map(|x| x.shore).sum();
            out.push(step(
                pick(lang, &["Relación media", "Mean ratio", "Relação média"]),
                &sec,
                format!(
                    "{} {}",
                    v.len(),
                    pick(
                        lang,
                        &[
                            "viajes: suma del buque entre suma de tierra",
                            "voyages: vessel sum over shore sum",
                            "viagens: soma do navio sobre soma da terra"
                        ]
                    )
                ),
                sv / ss,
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
            if p.vef.is_some() {
                let (qv, qs) = v
                    .iter()
                    .zip(&p.qualifies)
                    .filter(|(_, q)| **q)
                    .fold((0.0, 0.0), |(a, b), (x, _)| (a + x.vessel, b + x.shore));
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
                    qv / qs,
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
}
