//! Pantalla Probador: volumen base de un probador por extracción de agua (API MPMS 12.2.4), en
//! unidades USC (in³, °F, psig), con dos modos: una pasada (llenados de las medidas de prueba)
//! y el BPV con la repetibilidad de las pasadas o viajes aceptados. El tercer modo, pesando el
//! agua (API MPMS 4.9.4), está en `prover_gm`.

use crate::form::Screen;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, Kind, ModForm, Problem, Spec, block, fx, lines, localize_cite, need, need_pos,
    num, numbers, pick, plain, row, step,
};
use crate::prover_gm as gm;
use crate::steps::Step;
use api_core::calculator::TempUnit;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms12_2_4 as w;

const PASS: &[&str] = &["pasada"];
const BPV: &[&str] = &["bpv"];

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

const WATERDRAW: [Field; 12] = [
    f(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        Kind::Choice(&[
            (
                "pasada",
                [
                    "Una pasada (llenados)",
                    "One pass (fills)",
                    "Uma passagem (enchimentos)",
                ],
            ),
            (
                "bpv",
                [
                    "BPV y repetibilidad",
                    "BPV and repeatability",
                    "BPV e repetibilidade",
                ],
            ),
            (
                gm::MODE,
                [
                    "Volumen base pesando el agua",
                    "Base volume by weighing the water",
                    "Volume base pesando a água",
                ],
            ),
        ]),
        false,
        None,
        &[],
    ),
    f(
        "llenados",
        [
            "Llenados: BMV, SR, Ttm y CTDW por renglón",
            "Fills: BMV, SR, Ttm and CTDW per line",
            "Enchimentos: BMV, SR, Ttm e CTDW por linha",
        ],
        Kind::Area,
        false,
        Some([
            "Uno por medida de prueba: volumen base (in³), lectura de la escala con su signo (in³), temperatura del agua (°F) y CTDW (de MPMS 11.2.3). Sin el CTDW, se calcula con MPMS 11.4.1 §6.7 desde Tp y Ttm.",
            "One per test measure: base volume (in³), scale reading with its sign (in³), water temperature (°F) and CTDW (from MPMS 11.2.3). Without the CTDW, it is calculated with MPMS 11.4.1 §6.7 from Tp and Ttm.",
            "Um por medida de prova: volume base (in³), leitura da escala com sinal (in³), temperatura da água (°F) e CTDW (da MPMS 11.2.3). Sem o CTDW, calcula-se com a MPMS 11.4.1 §6.7 a partir de Tp e Ttm.",
        ]),
        PASS,
    ),
    f(
        "gcm",
        [
            "Coeficiente cúbico de las medidas, Gcm (×10⁻⁶ /°F)",
            "Test measure cubical coefficient, Gcm (×10⁻⁶ /°F)",
            "Coeficiente cúbico das medidas, Gcm (×10⁻⁶ /°F)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "tp",
        [
            "Temperatura en el probador (°F)",
            "Prover temperature (°F)",
            "Temperatura no provador (°F)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "pp",
        [
            "Presión en el probador (psig, opcional)",
            "Prover pressure (psig, optional)",
            "Pressão no provador (psig, opcional)",
        ],
        Kind::Num,
        true,
        None,
        PASS,
    ),
    f(
        "gc",
        [
            "Coeficiente cúbico del probador, Gc (×10⁻⁶ /°F)",
            "Prover cubical coefficient, Gc (×10⁻⁶ /°F)",
            "Coeficiente cúbico do provador, Gc (×10⁻⁶ /°F)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "pared",
        ["Pared del probador", "Prover wall", "Parede do provador"],
        Kind::Choice(&[
            (
                "simple",
                [
                    "Simple (CPSp con ID, E y WT)",
                    "Single (CPSp from ID, E and WT)",
                    "Simples (CPSp com ID, E e WT)",
                ],
            ),
            (
                "doble",
                [
                    "Doble pared o tanque abierto (CPSp = 1)",
                    "Double wall or open tank (CPSp = 1)",
                    "Parede dupla ou tanque aberto (CPSp = 1)",
                ],
            ),
        ]),
        false,
        None,
        PASS,
    ),
    f(
        "id",
        [
            "Diámetro interior, ID (in)",
            "Inside diameter, ID (in)",
            "Diâmetro interno, ID (in)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "wt",
        [
            "Espesor de pared, WT (in)",
            "Wall thickness, WT (in)",
            "Espessura da parede, WT (in)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "e",
        [
            "Módulo de elasticidad, E (psi)",
            "Modulus of elasticity, E (psi)",
            "Módulo de elasticidade, E (psi)",
        ],
        Kind::Num,
        false,
        None,
        PASS,
    ),
    f(
        "volumenes",
        [
            "Volúmenes de las pasadas, WDzb (in³)",
            "Pass volumes, WDzb (in³)",
            "Volumes das passagens, WDzb (in³)",
        ],
        Kind::Area,
        false,
        Some([
            "Separados por espacios o renglones, en el orden en que se hicieron.",
            "Separated by spaces or lines, in the order they were run.",
            "Separados por espaços ou linhas, na ordem em que foram feitos.",
        ]),
        BPV,
    ),
    f(
        "tipo",
        ["Probador", "Prover", "Provador"],
        Kind::Choice(&[
            (
                "uni",
                [
                    "Unidireccional: cada pasada es un volumen",
                    "Unidirectional: each pass is a volume",
                    "Unidirecional: cada passagem é um volume",
                ],
            ),
            (
                "bi",
                [
                    "Bidireccional: ida y vuelta suman un viaje",
                    "Bidirectional: out and back add up to a round trip",
                    "Bidirecional: ida e volta somam uma viagem",
                ],
            ),
        ]),
        false,
        None,
        BPV,
    ),
];

static FIELDS: [Field; WATERDRAW.len() + gm::FIELDS.len()] = {
    let mut all = [WATERDRAW[0]; WATERDRAW.len() + gm::FIELDS.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < WATERDRAW.len() {
            WATERDRAW[i]
        } else {
            gm::FIELDS[i - WATERDRAW.len()]
        };
        i += 1;
    }
    all
};

/// Llenados completos (BMV, SR, Ttm, CTDW). Un renglón de tres números no trae el CTDW: se
/// calcula con MPMS 11.4.1 §6.7 (agua en la medida de prueba sobre agua en el probador, a
/// Ttm y Tp) y se marca como calculado.
fn complete_fills(fills: &[Vec<f64>], tp: f64) -> Option<Vec<([f64; 4], Option<f64>)>> {
    fills
        .iter()
        .map(|l| match l.as_slice() {
            [b, sr, ttm, ctdw] => Some(([*b, *sr, *ttm, *ctdw], None)),
            [b, sr, ttm] => {
                let c = api_core::mpms11_4_1::ctdw(tp, *ttm, TempUnit::F).ok()?;
                Some(([*b, *sr, *ttm, c.ctdw], Some(c.ctdw_raw)))
            }
            _ => None,
        })
        .collect()
}

/// Alguna temperatura de un CTDW calculado queda fuera de 1 a 40 °C (MPMS 11.4.1 §5).
fn ctdw_out_of_range(full: &[([f64; 4], Option<f64>)], tp: f64) -> bool {
    full.iter().any(|(l, c)| {
        c.is_some()
            && api_core::mpms11_4_1::ctdw(tp, l[2], TempUnit::F).is_ok_and(|x| x.out_of_range)
    })
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    match f.get("modo") {
        "bpv" => return bpv(f, lang),
        gm::MODE => return gm::compute(f, lang),
        _ => {}
    }
    let fills = lines(f.get("llenados"))?;
    if fills.is_empty() {
        return Err(Problem::Missing("llenados"));
    }
    if fills.iter().any(|l| l.len() != 4 && l.len() != 3) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Cada llenado lleva cuatro números: BMV, SR, Ttm y CTDW (o tres, sin el CTDW, para calcularlo).",
                    "Each fill takes four numbers: BMV, SR, Ttm and CTDW (or three, without the CTDW, to calculate it).",
                    "Cada enchimento leva quatro números: BMV, SR, Ttm e CTDW (ou três, sem o CTDW, para calculá-lo).",
                ],
            )
            .to_string(),
        ));
    }
    let tp = need(f, "tp")?;
    let full = complete_fills(&fills, tp).ok_or(Problem::Missing("tp"))?;
    let computed = full.iter().any(|(_, c)| c.is_some());
    let fills: Vec<Vec<f64>> = full.iter().map(|(l, _)| l.to_vec()).collect();
    let gcm = need(f, "gcm")? * 1e-6;
    let double = f.get("pared") == "doble";
    let (id, wt, e) = if double {
        (0.0, 1.0, 1.0)
    } else {
        (need_pos(f, "id")?, need_pos(f, "wt")?, need_pos(f, "e")?)
    };
    if fills.iter().any(|l| l[0] <= 0.0 || l[3] <= 0.0) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "El BMV y el CTDW de cada llenado deben ser mayores que cero.",
                    "Each fill's BMV and CTDW must be greater than zero.",
                    "O BMV e o CTDW de cada enchimento devem ser maiores que zero.",
                ],
            )
            .to_string(),
        ));
    }
    if !double && (wt <= 0.0 || e <= 0.0) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "El espesor y el módulo deben ser mayores que cero.",
                    "Thickness and modulus must be greater than zero.",
                    "A espessura e o módulo devem ser maiores que zero.",
                ],
            )
            .to_string(),
        ));
    }
    let p = w::pass(&w::PassInput {
        fills: fills
            .iter()
            .map(|l| w::Fill {
                bmv: l[0],
                sr: l[1],
                ttm: l[2],
                gcm,
                ctdw: l[3],
            })
            .collect(),
        tp,
        pp: num(f, "pp", false)?.unwrap_or(0.0),
        gc: need(f, "gc")? * 1e-6,
        id,
        e,
        wt,
        tb: 60.0,
        f: w::F_USC,
        double_wall: double,
    });
    let mut each = Vec::new();
    for (i, x) in p.fills.iter().enumerate() {
        let k = i + 1;
        if let Some(raw) = full[i].1 {
            each.push(row(lang, &format!("CTDW {k}"), full[i].0[3], 6, raw, 9));
        }
        each.push(row(lang, &format!("BMVa {k} (in³)"), x.bmva, 2, x.bmva, 2));
        each.push(row(lang, &format!("CCTS {k}"), x.ccts, 6, x.ccts, 6));
        each.push(row(lang, &format!("WD {k} (in³)"), x.wd, 4, x.wd, 4));
    }
    Ok(vec![
        block(lang, &["Llenados", "Fills", "Enchimentos"], each).with_note_if(
            computed,
            pick(
                lang,
                &[
                    "CTDW calculado con MPMS 11.4.1 §6.7 donde el renglón no lo trae. Los ejemplos de MPMS 12.2.4 usan los de MPMS 11.2.3, que pueden diferir en la sexta cifra.",
                    "CTDW calculated with MPMS 11.4.1 §6.7 where the line does not give it. The MPMS 12.2.4 examples use those of MPMS 11.2.3, which may differ in the sixth digit.",
                    "CTDW calculado com a MPMS 11.4.1 §6.7 onde a linha não o traz. Os exemplos da MPMS 12.2.4 usam os da MPMS 11.2.3, que podem diferir na sexta casa.",
                ],
            ),
        )
        .with_note_if(
            ctdw_out_of_range(&full, tp),
            pick(
                lang,
                &[
                    "Alguna temperatura de un CTDW calculado queda fuera de 1 a 40 °C, el rango de la ecuación de MPMS 11.4.1 (§5).",
                    "A temperature of a calculated CTDW is outside 1 to 40 °C, the range of the MPMS 11.4.1 equation (§5).",
                    "Alguma temperatura de um CTDW calculado fica fora de 1 a 40 °C, a faixa da equação da MPMS 11.4.1 (§5).",
                ],
            ),
        ),
        block(
            lang,
            &[
                "Pasada a 60 °F y 0 psig",
                "Pass at 60 °F and 0 psig",
                "Passagem a 60 °F e 0 psig",
            ],
            vec![
                row(lang, "WDz (in³)", p.wdz, 4, p.wdz, 4),
                row(lang, "CPSp", p.cpsp, 6, p.cpsp, 6),
                row(lang, "CPLp", p.cplp, 6, p.cplp, 6),
                row(lang, "WDzb (in³)", p.wdzb, 4, p.wdz / (p.cpsp * p.cplp), 6),
            ],
        ),
    ])
}

fn bpv(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let v = numbers(f.get("volumenes"))?;
    let bi = f.get("tipo") == "bi";
    if v.iter().any(|x| *x <= 0.0) {
        return Err(Problem::NotPositive("volumenes"));
    }
    if v.len() < 2 || (bi && v.len() % 2 != 0) {
        return Err(Problem::Bad(pick(lang, &[
            "Hacen falta al menos dos volúmenes; con probador bidireccional, en pares de ida y vuelta.",
            "At least two volumes are needed; with a bidirectional prover, in out-and-back pairs.",
            "São precisos pelo menos dois volumes; com provador bidirecional, em pares de ida e volta.",
        ]).to_string()));
    }
    let cpv: Vec<f64> = if bi {
        v.chunks(2).map(|c| r(c[0] + c[1], 1e-4)).collect()
    } else {
        v.clone()
    };
    let mut rows = Vec::new();
    // §9.1 y §9.2: cada rango (ida, vuelta y viaje redondo en el bidireccional) dentro de 0,020 %.
    let mut failing: Vec<&'static str> = Vec::new();
    let within = |x: f64| r(x, 0.001) <= 0.020;
    if bi {
        let out: Vec<f64> = v.iter().step_by(2).copied().collect();
        let back: Vec<f64> = v.iter().skip(1).step_by(2).copied().collect();
        if let (Some(a), Some(b)) = (w::range_percent(&out), w::range_percent(&back)) {
            if !within(a) {
                failing.push(pick(lang, &["ida", "outbound", "ida"]));
            }
            if !within(b) {
                failing.push(pick(lang, &["vuelta", "return", "volta"]));
            }
            rows.push(row(
                lang,
                pick(
                    lang,
                    &["Rango de ida (%)", "Outbound range (%)", "Faixa de ida (%)"],
                ),
                r(a, 0.001),
                3,
                a,
                5,
            ));
            rows.push(row(
                lang,
                pick(
                    lang,
                    &[
                        "Rango de vuelta (%)",
                        "Return range (%)",
                        "Faixa de volta (%)",
                    ],
                ),
                r(b, 0.001),
                3,
                b,
                5,
            ));
        }
        for (i, c) in cpv.iter().enumerate() {
            rows.push(row(
                lang,
                &format!(
                    "{} {} (in³)",
                    pick(lang, &["Viaje", "Round trip", "Viagem"]),
                    i + 1
                ),
                *c,
                4,
                *c,
                4,
            ));
        }
    }
    let range = w::range_percent(&cpv).unwrap_or(0.0);
    let b = w::bpv(&cpv).unwrap_or(0.0);
    rows.push(row(
        lang,
        pick(lang, &["Rango (%)", "Range (%)", "Faixa (%)"]),
        r(range, 0.001),
        3,
        range,
        5,
    ));
    if !within(range) {
        failing.push(if bi {
            pick(lang, &["viaje redondo", "round trip", "viagem redonda"])
        } else {
            pick(lang, &["pasadas", "passes", "passagens"])
        });
    }
    // Hacen falta al menos 3 pasadas o 3 viajes redondos consecutivos (§9.1 y §9.2).
    let few = cpv.len() < 3;
    let verdict = if few {
        pick(
            lang,
            &[
                "No: hacen falta al menos 3 corridas (§9.1 y §9.2)",
                "No: at least 3 runs are needed (§9.1 and §9.2)",
                "Não: são precisas pelo menos 3 corridas (§9.1 e §9.2)",
            ],
        )
        .to_string()
    } else if failing.is_empty() {
        pick(lang, &["Sí", "Yes", "Sim"]).to_string()
    } else {
        format!(
            "{}: {}",
            pick(lang, &["No, fuera", "No, outside", "Não, fora"]),
            failing.join(", ")
        )
    };
    rows.push(plain(
        pick(
            lang,
            &["Dentro de 0,020 %", "Within 0.020 %", "Dentro de 0,020 %"],
        ),
        verdict,
    ));
    rows.push(row(lang, "BPV (in³)", b, 4, b, 4));
    rows.push(row(lang, "BPV (gal)", r(b / 231.0, 1e-4), 4, b / 231.0, 6));
    rows.push(row(
        lang,
        "BPV (bbl)",
        r(b / 9702.0, 1e-5),
        5,
        b / 9702.0,
        7,
    ));
    Ok(vec![block(
        lang,
        &[
            "Volumen base a 60 °F y 0 psig",
            "Base volume at 60 °F and 0 psig",
            "Volume base a 60 °F e 0 psig",
        ],
        rows,
    )])
}

/// Pasos: en una pasada, CTSp, cada llenado (CTS de la medida, BMVa, CCTS y WD) y la pasada
/// (WDz, CPSp, CPLp y WDzb); en BPV, los viajes, el rango y el BPV. Los valores son los mismos
/// que da la pantalla; se omiten si el cálculo no sale.
fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    if f.get("modo") == gm::MODE {
        return gm::steps(f, lang);
    }
    compute(f, lang).ok()?;
    let sec = |s: &str| localize_cite(lang, s);
    let mut out = Vec::new();
    if f.get("modo") == "bpv" {
        let v = numbers(f.get("volumenes")).ok()?;
        let bi = f.get("tipo") == "bi";
        let cpv: Vec<f64> = if bi {
            v.chunks(2)
                .enumerate()
                .map(|(i, c)| {
                    let x = r(c[0] + c[1], 1e-4);
                    out.push(step(
                        &format!(
                            "{} {}",
                            pick(lang, &["Viaje redondo", "Round trip", "Viagem redonda"]),
                            i + 1
                        ),
                        &sec("MPMS 12.2.4 §9.2"),
                        format!("{} + {} in³", fx(lang, c[0], 4), fx(lang, c[1], 4)),
                        x,
                        4,
                        "in³",
                    ));
                    x
                })
                .collect()
        } else {
            v
        };
        let max = cpv.iter().copied().fold(f64::MIN, f64::max);
        let min = cpv.iter().copied().fold(f64::MAX, f64::min);
        out.push(step(
            pick(
                lang,
                &[
                    "Rango de repetibilidad",
                    "Repeatability range",
                    "Faixa de repetibilidade",
                ],
            ),
            &sec("MPMS 12.2.4 §9.4"),
            format!(
                "{} {} in³; {} {} in³",
                pick(lang, &["máx.", "max.", "máx."]),
                fx(lang, max, 4),
                pick(lang, &["mín.", "min.", "mín."]),
                fx(lang, min, 4)
            ),
            w::range_percent(&cpv)?,
            5,
            "%",
        ));
        let b = w::bpv(&cpv)?;
        out.push(step(
            pick(
                lang,
                &[
                    "BPV: promedio de los volúmenes aceptados",
                    "BPV: average of the accepted volumes",
                    "BPV: média dos volumes aceitos",
                ],
            ),
            &sec("MPMS 12.2.4 §8.1.12 y Tabla 8"),
            format!(
                "{} {}",
                cpv.len(),
                pick(lang, &["volúmenes", "volumes", "volumes"])
            ),
            b,
            4,
            "in³",
        ));
        out.push(step(
            pick(lang, &["BPV en galones", "BPV in gallons", "BPV em galões"]),
            &sec("MPMS 12.2.4 Tabla 8"),
            format!("{} in³; 231 in³/gal", fx(lang, b, 4)),
            b / 231.0,
            6,
            "gal",
        ));
        out.push(step(
            pick(
                lang,
                &["BPV en barriles", "BPV in barrels", "BPV em barris"],
            ),
            &sec("MPMS 12.2.4 Tabla 8"),
            format!("{} in³; 9702 in³/bbl", fx(lang, b, 4)),
            b / 9702.0,
            7,
            "bbl",
        ));
        return Some(out);
    }
    let gcm = need(f, "gcm").ok()? * 1e-6;
    let gc = need(f, "gc").ok()? * 1e-6;
    let tp = need(f, "tp").ok()?;
    let full = complete_fills(&lines(f.get("llenados")).ok()?, tp)?;
    let fills: Vec<Vec<f64>> = full.iter().map(|(l, _)| l.to_vec()).collect();
    let pp = num(f, "pp", false).ok()?.unwrap_or(0.0);
    let double = f.get("pared") == "doble";
    let ctsp = w::cts(tp, 60.0, gc);
    out.push(step(
        pick(
            lang,
            &[
                "CTS del probador, CTSp",
                "Prover CTS, CTSp",
                "CTS do provador, CTSp",
            ],
        ),
        &sec("MPMS 12.2.4 §10.2.1.1 y Tabla 7"),
        format!(
            "Tp = {} °F; Gc = {} ×10⁻⁶ /°F",
            fx(lang, tp, 1),
            crate::i18n::n(lang, f.get("gc").trim())
        ),
        1.0 + (tp - 60.0) * gc,
        9,
        "",
    ));
    let mut wds = Vec::new();
    for (i, l) in fills.iter().enumerate() {
        let k = i + 1;
        if let Some(raw) = full[i].1 {
            out.push(step(
                &format!("CTDW {k}"),
                &sec("MPMS 11.4.1 §6.7"),
                format!(
                    "Tp = {} °F; Ttm = {} °F",
                    fx(lang, tp, 1),
                    fx(lang, l[2], 1)
                ),
                raw,
                9,
                "",
            ));
        }
        let ctstm = w::cts(l[2], 60.0, gcm);
        out.push(step(
            &format!(
                "{} {k}, CTStm",
                pick(
                    lang,
                    &["CTS de la medida", "Test measure CTS", "CTS da medida"]
                )
            ),
            &sec("MPMS 12.2.4 §10.2.1.1"),
            format!(
                "Ttm = {} °F; Gcm = {} ×10⁻⁶ /°F",
                fx(lang, l[2], 1),
                crate::i18n::n(lang, f.get("gcm").trim())
            ),
            1.0 + (l[2] - 60.0) * gcm,
            9,
            "",
        ));
        let bmva = r(l[0] + l[1], 0.01);
        out.push(step(
            &format!("BMVa {k}"),
            &sec("MPMS 12.2.4 §12.1"),
            format!(
                "BMV = {} in³; SR = {} in³",
                fx(lang, l[0], 2),
                fx(lang, l[1], 2)
            ),
            bmva,
            2,
            "in³",
        ));
        let ccts = r(ctstm / ctsp, 1e-6);
        out.push(step(
            &format!("CCTS {k}"),
            &sec("MPMS 12.2.4 §12.1"),
            format!(
                "CTStm = {}; CTSp = {}",
                fx(lang, ctstm, 6),
                fx(lang, ctsp, 6)
            ),
            ctstm / ctsp,
            9,
            "",
        ));
        let wd = r(bmva * r(l[3], 1e-6) * ccts, 1e-4);
        out.push(step(
            &format!("WD {k}"),
            &sec("MPMS 12.2.4 §12.1, paso 3"),
            format!(
                "BMVa = {} in³; CTDW = {}; CCTS = {}",
                fx(lang, bmva, 2),
                fx(lang, l[3], 6),
                fx(lang, ccts, 6)
            ),
            bmva * r(l[3], 1e-6) * ccts,
            6,
            "in³",
        ));
        wds.push(wd);
    }
    let wdz = r(wds.iter().sum(), 1e-4);
    out.push(step(
        pick(
            lang,
            &[
                "Suma de los llenados, WDz",
                "Sum of the fills, WDz",
                "Soma dos enchimentos, WDz",
            ],
        ),
        &sec("MPMS 12.2.4 §12.1"),
        format!(
            "{} {}",
            wds.len(),
            pick(lang, &["llenados", "fills", "enchimentos"])
        ),
        wdz,
        4,
        "in³",
    ));
    let cpsp = if double {
        out.push(step(
            "CPSp",
            &sec("MPMS 12.2.4 §10.2.2.1"),
            pick(
                lang,
                &[
                    "doble pared: va en 1",
                    "double wall: it is 1",
                    "parede dupla: vale 1",
                ],
            )
            .to_string(),
            1.0,
            6,
            "",
        ));
        1.0
    } else {
        let (id, wt, e) = (
            need_pos(f, "id").ok()?,
            need_pos(f, "wt").ok()?,
            need_pos(f, "e").ok()?,
        );
        out.push(step(
            pick(
                lang,
                &[
                    "CPS del probador, CPSp",
                    "Prover CPS, CPSp",
                    "CPS do provador, CPSp",
                ],
            ),
            &sec("MPMS 12.2.4 §10.2.2.1"),
            format!(
                "Pp = {} psig; ID = {} in; WT = {} in; E = {} psi",
                fx(lang, pp, 1),
                crate::i18n::n(lang, f.get("id").trim()),
                crate::i18n::n(lang, f.get("wt").trim()),
                crate::i18n::n(lang, f.get("e").trim())
            ),
            1.0 + pp * id / (e * wt),
            9,
            "",
        ));
        w::cps(pp, id, e, wt)
    };
    let cplp = w::cpl_water(pp, w::F_USC);
    out.push(step(
        pick(
            lang,
            &["CPL del agua, CPLp", "Water CPL, CPLp", "CPL da água, CPLp"],
        ),
        &sec("MPMS 12.2.4 §10.1.2"),
        format!("Pp = {} psig; F = 3,2 ×10⁻⁶ /psi", fx(lang, pp, 1))
            .replace("3,2", &crate::i18n::n(lang, "3.2")),
        1.0 / (1.0 - pp * w::F_USC),
        9,
        "",
    ));
    out.push(step(
        pick(
            lang,
            &[
                "Pasada a 60 °F y 0 psig, WDzb",
                "Pass at 60 °F and 0 psig, WDzb",
                "Passagem a 60 °F e 0 psig, WDzb",
            ],
        ),
        &sec("MPMS 12.2.4 §12.1"),
        format!(
            "WDz = {} in³; CPSp = {}; CPLp = {}",
            fx(lang, wdz, 4),
            fx(lang, cpsp, 6),
            fx(lang, cplp, 6)
        ),
        wdz / (cpsp * cplp),
        6,
        "in³",
    ));
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    match f.get("modo") {
        "bpv" => "API MPMS 12.2.4 (1997, R2022) §8.1.12, §9 y Tabla 8",
        gm::MODE => "API MPMS 4.9.4 (2010, R2021) §5.2 y Anexo A",
        _ => "API MPMS 12.2.4 (1997, R2022) §7, §10 y §12.1",
    }
    .to_string()
}

pub static SPEC: Spec = Spec {
    screen: Screen::Prover,
    title: [
        "Volumen base del probador",
        "Base prover volume",
        "Volume base do provador",
    ],
    intro: [
        "Calibración con agua, medida con medidas de prueba (waterdraw; in³, °F y psig) o pesada en una balanza (MPMS 4.9.4). Con medidas de prueba, el CTDW se toma de MPMS 11.2.3 o, vacío, se calcula con MPMS 11.4.1, y no cubre los detectores externos; pesando el agua, sí.",
        "Calibration with water, measured with test measures (waterdraw; in³, °F and psig) or weighed on a scale (MPMS 4.9.4). With test measures, the CTDW comes from MPMS 11.2.3 or, if left out, is calculated with MPMS 11.4.1, and external detectors are not covered; by weighing the water, they are.",
        "Calibração com água, medida com medidas de prova (waterdraw; in³, °F e psig) ou pesada em uma balança (MPMS 4.9.4). Com medidas de prova, o CTDW vem da MPMS 11.2.3 ou, vazio, é calculado com a MPMS 11.4.1, e não cobre os detectores externos; pesando a água, sim.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "pasada"),
        ("pared", "simple"),
        ("tipo", "uni"),
        ("sis", "usc"),
        ("pg", "interno"),
        ("sent", "uni"),
    ],
    steps,
};

/// Ejemplo 1 de §13, pasada 1.
#[cfg(test)]
pub const EJ1: &str = "?pantalla=probador&modo=pasada&llenados=6931.27%20-4%2086.4%200.999932%0A1155.23%200%2086.5%200.999915%0A11551.50%2069%2086.4%200.999932%0A1155.23%2011.5%2086.5%200.999915&gcm=26.5&tp=86&pp=39&gc=18.6&id=5.761&wt=0.432&e=30000000";
/// Ejemplo 2 de §13: BPV de tres viajes redondos.
#[cfg(test)]
pub const EJ2_BPV: &str = "?pantalla=probador&modo=bpv&tipo=bi&volumenes=21179.6724%2021207.2762%2021182.1331%2021208.6287%2021182.1628%2021207.7040";

#[cfg(test)]
mod tests {
    use super::*;

    /// Sin el CTDW en los renglones, se calcula con MPMS 11.4.1 §6.7 desde Tp y Ttm (86 °F con
    /// 86,4 y 86,5 °F: 0,999939 y 0,999909), con su paso y su nota. El ejemplo de 12.2.4 trae
    /// 0,999932 y 0,999915 de MPMS 11.2.3: el WDzb cambia un poco, como se avisa.
    #[test]
    fn ctdw_from_water_temperatures_when_left_out() {
        let without = EJ1.replace("%200.999932", "").replace("%200.999915", "");
        let (f, problems) = SPEC.parse_query(&without);
        assert!(problems.is_empty(), "{problems:?}");
        let blocks = compute(&f, Lang::Es).unwrap();
        let fills = &blocks[0];
        let ctdw: Vec<&str> = fills
            .rows
            .iter()
            .filter(|x| x.unit.starts_with("CTDW"))
            .map(|x| x.rounded.as_str())
            .collect();
        assert_eq!(ctdw, ["0,999939", "0,999909", "0,999939", "0,999909"]);
        assert!(fills.notes.iter().any(|n| n.contains("MPMS 11.4.1 §6.7")));
        let st = steps(&f, Lang::Es).unwrap();
        let s1 = st.iter().find(|x| x.what == "CTDW 1").unwrap();
        assert!(s1.section.contains("11.4.1") && s1.data.contains("Ttm = 86,4 °F"));
        // Fuera de 1 a 40 °C (110 °F), con aviso.
        let hot = without.replace("tp=86", "tp=110");
        let (f, _) = SPEC.parse_query(&hot);
        assert!(
            compute(&f, Lang::Es).unwrap()[0]
                .notes
                .iter()
                .any(|n| n.contains("1 a 40 °C"))
        );
        // Con el CTDW escrito, nada cambia: ni nota ni paso de CTDW.
        let (f, _) = SPEC.parse_query(EJ1);
        assert!(compute(&f, Lang::Es).unwrap()[0].notes.is_empty());
        assert!(
            steps(&f, Lang::Es)
                .unwrap()
                .iter()
                .all(|x| x.what != "CTDW 1")
        );
        // Un renglón de dos números sigue siendo un error.
        let (f, _) =
            SPEC.parse_query(&EJ1.replace("6931.27%20-4%2086.4%200.999932", "6931.27%20-4"));
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
    }

    /// Pasos del ejemplo 1 de §13: cada paso redondeado da lo que imprime la norma.
    #[test]
    fn steps_of_example_1_and_example_2() {
        let (f, _) = SPEC.parse_query(EJ1);
        let st = steps(&f, Lang::Es).unwrap();
        let last = st.last().unwrap();
        assert_eq!(r(last.value, 1e-4), 20869.82);
        let cps = st.iter().find(|x| x.what.ends_with("CPSp")).unwrap();
        assert_eq!(r(cps.value, 1e-6), 1.000017);
        let cpl = st.iter().find(|x| x.what.ends_with("CPLp")).unwrap();
        assert_eq!(r(cpl.value, 1e-6), 1.000125);
        assert!(
            st.iter()
                .all(|x| !x.section.is_empty() && !x.data.is_empty())
        );
        // Inglés: secciones y textos sin español.
        let en = steps(&f, Lang::En).unwrap();
        assert!(
            en.iter()
                .all(|x| !x.section.contains(" y ") && !x.what.contains("medida"))
        );
        // BPV del ejemplo 2: tres viajes redondos y el BPV.
        let (f, _) = SPEC.parse_query(EJ2_BPV);
        let st = steps(&f, Lang::Es).unwrap();
        assert_eq!(
            st.iter()
                .filter(|x| x.what.starts_with("Viaje redondo"))
                .count(),
            3
        );
        let bpv = st.iter().find(|x| x.what.starts_with("BPV:")).unwrap();
        let b = compute(&f, Lang::Es).unwrap();
        let shown = b[0].rows.iter().find(|x| x.unit == "BPV (in³)").unwrap();
        assert_eq!(
            crate::i18n::n(Lang::Es, format!("{:.4}", bpv.value)),
            shown.rounded
        );
        // Sin resultado no hay pasos.
        let (f, _) = SPEC.parse_query("?modo=bpv&volumenes=1");
        assert!(steps(&f, Lang::Es).is_none());
    }

    #[test]
    fn example_1_pass_from_link() {
        let (f, p) = SPEC.parse_query(EJ1);
        assert!(p.is_empty(), "{p:?}");
        let b = compute(&f, Lang::Es).unwrap();
        let last = &b[1].rows;
        assert_eq!(last[1].rounded, "1,000017");
        assert_eq!(last[2].rounded, "1,000125");
        assert_eq!(last[3].rounded, "20869,8200");
    }

    #[test]
    fn example_1_bpv_and_example_2_trips() {
        let (f, _) = SPEC.parse_query("?modo=bpv&volumenes=20869.8200%2020870.1460%2020870.7816");
        let b = compute(&f, Lang::En).unwrap();
        let get = |u: &str| {
            b[0].rows
                .iter()
                .find(|r| r.unit == u)
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("BPV (in³)"), "20870.2492");
        assert_eq!(get("Range (%)"), "0.005");
        let (f, _) = SPEC.parse_query("?modo=bpv&tipo=bi&volumenes=21179.6724%2021207.2762%2021182.1331%2021208.6287%2021182.1628%2021207.7040");
        let b = compute(&f, Lang::En).unwrap();
        let get = |u: &str| {
            b[0].rows
                .iter()
                .find(|r| r.unit == u)
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("BPV (in³)"), "42389.1924");
        assert_eq!(get("BPV (bbl)"), "4.36912");
        assert_eq!(get("Range (%)"), "0.009");
        assert_eq!(get("Within 0.020 %"), "Yes");
    }

    fn verdict(q: &str) -> String {
        let b = compute(&SPEC.parse_query(q).0, Lang::Es).unwrap();
        b[0].rows
            .iter()
            .find(|r| r.unit == "Dentro de 0,020 %")
            .unwrap()
            .rounded
            .clone()
    }

    #[test]
    fn verdict_checks_each_range_and_the_run_count() {
        // §9.2: ida y vuelta en 0,100 % no pasan aunque el viaje redondo sí.
        assert_eq!(
            verdict("?modo=bpv&tipo=bi&volumenes=20000%2020020%2020020%2020000%2020010%2020010"),
            "No, fuera: ida, vuelta"
        );
        // §9.1 y §9.2: con menos de 3 corridas no hay «Sí».
        assert!(
            verdict("?modo=bpv&tipo=bi&volumenes=21180%2021210").starts_with("No: hacen falta")
        );
        assert!(verdict("?modo=bpv&volumenes=20869.82%2020870.15").starts_with("No: hacen falta"));
        assert_eq!(
            verdict("?modo=bpv&volumenes=20869.8200%2020870.1460%2020870.7816"),
            "Sí"
        );
        assert_eq!(
            compute(
                &SPEC.parse_query("?modo=bpv&volumenes=-1%20-2%20-1.5").0,
                Lang::Es
            ),
            Err(Problem::NotPositive("volumenes"))
        );
    }

    /// Ejemplo 1 de §13, pasada 1, escrito siguiendo los rótulos con los nombres de la norma.
    #[test]
    fn example_1_by_labels() {
        let (link, _) = SPEC.parse_query(EJ1);
        let f = crate::modules::by_labels(
            &SPEC,
            "pasada",
            &[
                ("BMV, SR, Ttm y CTDW", link.get("llenados")),
                ("medidas, Gcm", "26.5"),
                ("Temperatura en el probador", "86"),
                ("Presión en el probador", "39"),
                ("del probador, Gc", "18.6"),
                ("Diámetro interior, ID", "5.761"),
                ("Espesor de pared, WT", "0.432"),
                ("Módulo de elasticidad, E", "30000000"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(b[1].rows[3].rounded, "20869,8200");
    }

    #[test]
    fn bad_fills_and_link() {
        let (f, p) = SPEC.parse_query("?modo=pasada&llenados=1%202&tp=x");
        assert_eq!(p, vec!["tp"]);
        // Con un dato malo en el enlace no se calcula con lo demás (README, «Enlaces»).
        assert!(SPEC.is_empty(&f));
        let mut f = f;
        f.set("llenados", "1 2".into());
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
    }
}
