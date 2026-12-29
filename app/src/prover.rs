//! Pantalla Probador: volumen base de un probador por extracción de agua (API MPMS 12.2.4), en
//! unidades USC (in³, °F, psig), con dos modos: una pasada (llenados de las medidas de prueba)
//! y el BPV con la repetibilidad de las pasadas o viajes aceptados. En un tanque abierto, cada
//! corrida lleva las lecturas de sus escalas y el BPV objetivo (§12.2). El tercer modo, pesando
//! el agua (API MPMS 4.9.4), está en `prover_gm`.

use crate::conv::Row;
use crate::form::Screen;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, Kind, ModForm, Problem, Spec, block, fx, lines, localize_cite, need, need_pos,
    norm_problem, num, numbers, pick, plain, row, step, with_cite,
};
use crate::prover_gm as gm;
use crate::steps::Step;
use api_core::calculator::TempUnit;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms12_2_4 as w;
use api_core::norm::Norm;

const PASS: &[&str] = &["pasada"];
const BPV: &[&str] = &["bpv"];
const TANK: &[&str] = &["tanque"];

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

const WATERDRAW: [Field; 15] = [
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
            "Uno por medida de prueba: volumen base (in³), lectura de la escala con su signo (in³), temperatura del agua (°F) y CTDW (de MPMS 11.2.3). Sin el CTDW, se calcula con MPMS 11.4.1 §6.7 desde Tp y Ttm. Si una medida tiene otro Gcm, escríbelo de quinto número (×10⁻⁶ /°F); ahí, un CTDW de 0 se calcula.",
            "One per test measure: base volume (in³), scale reading with its sign (in³), water temperature (°F) and CTDW (from MPMS 11.2.3). Without the CTDW, it is calculated with MPMS 11.4.1 §6.7 from Tp and Ttm. If a measure has a different Gcm, write it as the fifth number (×10⁻⁶ /°F); there, a CTDW of 0 is calculated.",
            "Um por medida de prova: volume base (in³), leitura da escala com sinal (in³), temperatura da água (°F) e CTDW (da MPMS 11.2.3). Sem o CTDW, calcula-se com a MPMS 11.4.1 §6.7 a partir de Tp e Ttm. Se uma medida tiver outro Gcm, escreva-o como quinto número (×10⁻⁶ /°F); aí, um CTDW de 0 é calculado.",
        ]),
        PASS,
    )
    .qty(),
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
    )
    .when("pared", &["simple", "doble"]),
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
                    "Doble pared (CPSp = 1)",
                    "Double wall (CPSp = 1)",
                    "Parede dupla (CPSp = 1)",
                ],
            ),
            (
                "tanque",
                [
                    "Tanque abierto (CPSp y CPLp = 1)",
                    "Open tank (CPSp and CPLp = 1)",
                    "Tanque aberto (CPSp e CPLp = 1)",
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
    )
    .when("pared", &["simple"]),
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
    )
    .when("pared", &["simple"]),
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
    )
    .when("pared", &["simple"]),
    f(
        "tipo",
        ["Probador", "Prover", "Provador"],
        Kind::Choice(&[
            (
                "uni",
                [
                    "Unidireccional: un volumen por pasada",
                    "Unidirectional: each pass is a volume",
                    "Unidirecional: um volume por passagem",
                ],
            ),
            (
                "bi",
                [
                    "Bidireccional: suma ida y vuelta",
                    "Bidirectional: adds out and back",
                    "Bidirecional: soma ida e volta",
                ],
            ),
            (
                "tanque",
                [
                    "Tanque abierto: corridas con escalas",
                    "Open tank: runs with their scales",
                    "Tanque aberto: corridas com escalas",
                ],
            ),
        ]),
        false,
        None,
        BPV,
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
    )
    .when("tipo", &["uni", "bi"])
    .qty(),
    f(
        "corridas",
        [
            "Corridas: WDzb, SRu y SRl por renglón",
            "Runs: WDzb, SRu and SRl per line",
            "Corridas: WDzb, SRu e SRl por linha",
        ],
        Kind::Area,
        false,
        Some([
            "WDzb en in³, de «Una pasada»; lecturas de la escala superior (SRu) e inferior (SRl) del tanque, con su signo. Sin escala inferior, SRl = 0.",
            "WDzb in in³, from “One pass”; upper (SRu) and lower (SRl) scale readings of the tank, with their sign. Without a lower scale, SRl = 0.",
            "WDzb em in³, de «Uma passagem»; leituras da escala superior (SRu) e inferior (SRl) do tanque, com sinal. Sem escala inferior, SRl = 0.",
        ]),
        BPV,
    )
    .when("tipo", TANK)
    .qty(),
    f(
        "objetivo",
        ["BPV objetivo", "Targeted BPV", "BPV alvo"],
        Kind::Num,
        false,
        None,
        BPV,
    )
    .when("tipo", TANK)
    .narrow()
    .qty(),
    f(
        "escala",
        [
            "Escalas y objetivo en",
            "Scales and target in",
            "Escalas e alvo em",
        ],
        Kind::Choice(&[
            ("gal", ["galones", "gallons", "galões"]),
            ("bbl", ["barriles", "barrels", "barris"]),
        ]),
        false,
        None,
        BPV,
    )
    .when("tipo", TANK)
    .narrow(),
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

/// Un llenado leído de su renglón, ya con el CTDW y el Gcm que usa el cálculo.
struct FillLine {
    bmv: f64,
    sr: f64,
    ttm: f64,
    ctdw: f64,
    /// CTDW sin redondear, si se calculó.
    ctdw_raw: Option<f64>,
    /// Gcm propio de la medida (×10⁻⁶ /°F), si el renglón lo trae.
    own_gcm: Option<f64>,
}

/// Llenados completos. Cuatro números son BMV, SR, Ttm y CTDW; tres, sin el CTDW, que se calcula
/// con MPMS 11.4.1 §6.7 (agua en la medida de prueba sobre agua en el probador, a Ttm y Tp). El
/// Gcm propio de una medida (§10.2.1: vale el de su certificado) es siempre el quinto número, para
/// que cuatro no puedan leerse de dos formas; en ese renglón, un CTDW de 0 se calcula.
fn complete_fills(fills: &[Vec<f64>], tp: f64) -> Option<Vec<FillLine>> {
    fills
        .iter()
        .map(|l| {
            let (bmv, sr, ttm, given, own_gcm) = match l.as_slice() {
                [b, sr, t] => (*b, *sr, *t, None, None),
                [b, sr, t, c] => (*b, *sr, *t, Some(*c), None),
                [b, sr, t, c, g] => (*b, *sr, *t, (*c != 0.0).then_some(*c), Some(*g)),
                _ => return None,
            };
            let (ctdw, ctdw_raw) = match given {
                Some(c) => (c, None),
                None => {
                    let c = api_core::mpms11_4_1::ctdw(tp, ttm, TempUnit::F).ok()?;
                    (c.ctdw, Some(c.ctdw_raw))
                }
            };
            Some(FillLine {
                bmv,
                sr,
                ttm,
                ctdw,
                ctdw_raw,
                own_gcm,
            })
        })
        .collect()
}

/// Con las formas de los renglones ya revisadas, `complete_fills` solo falla si el agua no es
/// líquida (MPMS 11.4.1, de 0 a 100 °C).
fn water_not_liquid(lang: Lang) -> Problem {
    Problem::Bad(
        pick(
            lang,
            &[
                "Para calcular el CTDW, las temperaturas del agua van de 32 a 212 °F (0 a 100 °C): revisa Tp y Ttm (MPMS 11.4.1 §5).",
                "To calculate the CTDW, water temperatures go from 32 to 212 °F (0 to 100 °C): check Tp and Ttm (MPMS 11.4.1 §5).",
                "Para calcular o CTDW, as temperaturas da água vão de 32 a 212 °F (0 a 100 °C): confira Tp e Ttm (MPMS 11.4.1 §5).",
            ],
        )
        .to_string(),
    )
}

/// Alguna temperatura de un CTDW calculado queda fuera de 1 a 40 °C (MPMS 11.4.1 §5).
fn ctdw_out_of_range(full: &[FillLine], tp: f64) -> bool {
    full.iter().any(|l| {
        l.ctdw_raw.is_some()
            && api_core::mpms11_4_1::ctdw(tp, l.ttm, TempUnit::F).is_ok_and(|x| x.out_of_range)
    })
}

/// El menor coeficiente que se acepta (×10⁻⁶): el del Invar, el menor de las tablas, es 0,8.
/// Criterio nuestro, para no aceptar callado un 0,0000265 escrito como lo imprime la norma.
const MIN_COEFFICIENT: f64 = 0.1;

fn check_coefficient(lang: Lang, x: f64, key: &'static str) -> Result<f64, Problem> {
    if x >= MIN_COEFFICIENT {
        return Ok(x * 1e-6);
    }
    let l = SPEC.label(lang, key);
    Err(Problem::Bad(match lang {
        Lang::Es => format!("«{l}» ya va en ×10⁻⁶: escribe 26,5, no 0,0000265."),
        Lang::En => format!("“{l}” is already in ×10⁻⁶: write 26.5, not 0.0000265."),
        Lang::Pt => format!("«{l}» já vai em ×10⁻⁶: escreva 26,5, não 0,0000265."),
    }))
}

/// Una pasada lista para calcular: los llenados y los datos del probador.
fn read_pass(f: &ModForm, lang: Lang) -> Result<(Vec<FillLine>, w::PassInput), Problem> {
    let fills = lines(f.get("llenados"))?;
    if fills.is_empty() {
        return Err(Problem::Missing("llenados"));
    }
    if fills.iter().any(|l| !(3..=5).contains(&l.len())) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Cada llenado lleva cuatro números: BMV, SR, Ttm y CTDW (tres, sin el CTDW, para calcularlo; cinco, con el Gcm de esa medida).",
                    "Each fill takes four numbers: BMV, SR, Ttm and CTDW (three, without the CTDW, to calculate it; five, with that measure's Gcm).",
                    "Cada enchimento leva quatro números: BMV, SR, Ttm e CTDW (três, sem o CTDW, para calculá-lo; cinco, com o Gcm dessa medida).",
                ],
            )
            .to_string(),
        ));
    }
    let tp = need(f, "tp")?;
    let full = complete_fills(&fills, tp).ok_or_else(|| water_not_liquid(lang))?;
    if full.iter().any(|l| l.bmv <= 0.0 || l.ctdw <= 0.0) {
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
    // El Gcm general solo hace falta si algún renglón no trae el suyo.
    let gcm = if full.iter().any(|l| l.own_gcm.is_none()) {
        check_coefficient(lang, need(f, "gcm")?, "gcm")?
    } else {
        0.0
    };
    let mut list = Vec::with_capacity(full.len());
    for l in &full {
        list.push(w::Fill {
            bmv: l.bmv,
            sr: l.sr,
            ttm: l.ttm,
            gcm: match l.own_gcm {
                Some(g) => check_coefficient(lang, g, "gcm")?,
                None => gcm,
            },
            ctdw: l.ctdw,
        });
    }
    let wall = f.get("pared");
    let (id, wt, e) = if wall == "simple" {
        (need_pos(f, "id")?, need_pos(f, "wt")?, need_pos(f, "e")?)
    } else {
        (0.0, 1.0, 1.0)
    };
    // Un tanque abierto está a la presión atmosférica: Pp = 0 (§12.2.3 paso 6).
    let pp = if wall == "tanque" {
        0.0
    } else {
        num(f, "pp", false)?.unwrap_or(0.0)
    };
    if pp < 0.0 {
        return Err(Problem::Negative("pp"));
    }
    if pp * w::F_USC >= 1.0 {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Revisa la presión en el probador: con ese valor no hay CPLp del agua (§10.1.2).",
                    "Check the prover pressure: there is no water CPLp with that value (§10.1.2).",
                    "Revise a pressão no provador: com esse valor não há CPLp da água (§10.1.2).",
                ],
            )
            .to_string(),
        ));
    }
    let input = w::PassInput {
        fills: list,
        tp,
        pp,
        gc: check_coefficient(lang, need(f, "gc")?, "gc")?,
        id,
        e,
        wt,
        tb: 60.0,
        f: w::F_USC,
        double_wall: wall != "simple",
    };
    Ok((full, input))
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    if f.get("modo") == gm::MODE {
        return gm::compute(f, lang);
    }
    if f.get("modo") == "bpv" {
        return if f.get("tipo") == "tanque" {
            tank_bpv(f, lang)
        } else {
            bpv(f, lang)
        };
    }
    let (full, input) = read_pass(f, lang)?;
    let tp = input.tp;
    let computed = full.iter().any(|l| l.ctdw_raw.is_some());
    let p = w::pass(&input);
    // Una lectura SR que vacía la medida, o temperaturas imposibles, no dan un volumen.
    if p.fills.iter().any(|x| x.bmva <= 0.0 || x.wd <= 0.0) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Un llenado sale con volumen cero o negativo: revisa su SR y las temperaturas.",
                    "A fill comes out with a zero or negative volume: check its SR and the temperatures.",
                    "Um enchimento sai com volume zero ou negativo: revise a sua SR e as temperaturas.",
                ],
            )
            .to_string(),
        ));
    }
    let mut each = Vec::new();
    for (i, x) in p.fills.iter().enumerate() {
        let k = i + 1;
        if let Some(raw) = full[i].ctdw_raw {
            each.push(row(lang, &format!("CTDW {k}"), full[i].ctdw, 6, raw, 9));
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
    let text = pick(
        lang,
        &[
            "Hacen falta al menos dos volúmenes; con probador bidireccional, en pares de ida y vuelta.",
            "At least two volumes are needed; with a bidirectional prover, in out-and-back pairs.",
            "São precisos pelo menos dois volumes; com provador bidirecional, em pares de ida e volta.",
        ],
    );
    w::range_percent(&v).map_err(|e| norm_problem(lang, &e, text))?;
    if bi && v.len() % 2 != 0 {
        let c = Norm::Mpms12_2_4.at("§9.2");
        return Err(Problem::Bad(with_cite(lang, c, text)));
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
        if let (Ok(a), Ok(b)) = (w::range_percent(&out), w::range_percent(&back)) {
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
        pick(lang, &YES).to_string()
    } else {
        format!(
            "{}: {}",
            pick(lang, &["No, fuera", "No, outside", "Não, fora"]),
            failing.join(", ")
        )
    };
    rows.push(plain(pick(lang, &WITHIN), verdict));
    rows.extend(bpv_rows(lang, b));
    Ok(vec![block(lang, &BASE_VOLUME, rows)])
}

const BASE_VOLUME: [&str; 3] = [
    "Volumen base a 60 °F y 0 psig",
    "Base volume at 60 °F and 0 psig",
    "Volume base a 60 °F e 0 psig",
];
const WITHIN: [&str; 3] = ["Dentro de 0,020 %", "Within 0.020 %", "Dentro de 0,020 %"];
const YES: [&str; 3] = ["Sí", "Yes", "Sim"];

/// El BPV en in³, galones y barriles, cada uno con los decimales de la Tabla 8 para su tamaño.
fn bpv_rows(lang: Lang, b: f64) -> [Row; 3] {
    let converted = |name: &str, x: f64, dec: usize| {
        let raw = (dec + 2).max(6);
        row(lang, name, r(x, 10f64.powi(-(dec as i32))), dec, x, raw)
    };
    let (gal, bbl) = (b / w::IN3_PER_GAL, b / w::IN3_PER_BBL);
    [
        row(lang, "BPV (in³)", b, 4, b, 4),
        converted("BPV (gal)", gal, w::gal_decimals(gal)),
        converted("BPV (bbl)", bbl, w::bbl_decimals(bbl)),
    ]
}

/// Corridas de un tanque abierto: WDzb, SRu y SRl (en in³) y el BPV objetivo (en in³).
struct TankRuns {
    runs: Vec<[f64; 3]>,
    target: f64,
    /// in³ por unidad de las escalas.
    k: f64,
    unit: &'static str,
}

impl TankRuns {
    /// CPV de cada corrida (§12.2.3 paso 7).
    fn cpv(&self) -> Vec<f64> {
        self.runs
            .iter()
            .map(|[wdzb, u, l]| w::tank_cpv(*wdzb, u * self.k, l * self.k, self.target * self.k))
            .collect()
    }

    /// Diferencia con el objetivo, en %.
    fn off_target(&self, v: f64) -> f64 {
        (v / (self.target * self.k) - 1.0) * 100.0
    }
}

fn read_tank(f: &ModForm, lang: Lang) -> Result<TankRuns, Problem> {
    let l = lines(f.get("corridas"))?;
    if l.is_empty() {
        return Err(Problem::Missing("corridas"));
    }
    let runs: Vec<[f64; 3]> = l
        .iter()
        .filter_map(|x| <[f64; 3]>::try_from(x.as_slice()).ok())
        .collect();
    // La escala superior marca el volumen acumulado y la inferior queda cerca de cero (§12.2.2).
    if runs.len() != l.len() || runs.iter().any(|x| x[0] <= 0.0 || x[1] <= x[2]) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Cada corrida lleva tres números: WDzb (mayor que cero), SRu y SRl, con SRu mayor que SRl.",
                    "Each run takes three numbers: WDzb (greater than zero), SRu and SRl, with SRu greater than SRl.",
                    "Cada corrida leva três números: WDzb (maior que zero), SRu e SRl, com SRu maior que SRl.",
                ],
            )
            .to_string(),
        ));
    }
    let (unit, k) = if f.get("escala") == "bbl" {
        ("bbl", w::IN3_PER_BBL)
    } else {
        ("gal", w::IN3_PER_GAL)
    };
    let t = TankRuns {
        runs,
        target: need_pos(f, "objetivo")?,
        k,
        unit,
    };
    if t.cpv().iter().any(|x| *x <= 0.0) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "El CPV sale cero o negativo: revisa las escalas, el objetivo y su unidad.",
                    "The CPV comes out zero or negative: check the scales, the target and their unit.",
                    "O CPV sai zero ou negativo: revise as escalas, o alvo e a sua unidade.",
                ],
            )
            .to_string(),
        ));
    }
    Ok(t)
}

/// BPV de un tanque abierto (§12.2.3 paso 7 a §12.2.7): el CPV de cada corrida, su rango (dos
/// corridas o más dentro de 0,020 %, §9.3 a), el promedio y lo que falta para el objetivo. Una
/// sola corrida es la comprobación tras ajustar las escalas: a ±0,010 % del objetivo (§9.3 b).
fn tank_bpv(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let t = read_tank(f, lang)?;
    let cpv = t.cpv();
    let mut rows: Vec<Row> = cpv
        .iter()
        .enumerate()
        .map(|(i, c)| row(lang, &format!("CPV {} (in³)", i + 1), *c, 4, *c, 4))
        .collect();
    let off_row = |x: f64| {
        row(
            lang,
            pick(
                lang,
                &[
                    "Diferencia con el objetivo (%)",
                    "Difference from target (%)",
                    "Diferença com o alvo (%)",
                ],
            ),
            r(x, 0.001),
            3,
            x,
            5,
        )
    };
    let yes_no = |ok: bool| pick(lang, if ok { &YES } else { &["No", "No", "Não"] }).to_string();
    if let [only] = cpv[..] {
        let off = t.off_target(only);
        rows.push(off_row(off));
        rows.push(plain(
            pick(
                lang,
                &[
                    "Dentro de ±0,010 %",
                    "Within ±0.010 %",
                    "Dentro de ±0,010 %",
                ],
            ),
            yes_no(r(off, 0.001).abs() <= 0.010),
        ));
        return Ok(vec![block(lang, &BASE_VOLUME, rows).with_note_if(
            true,
            pick(
                lang,
                &[
                    "Una sola corrida solo comprueba las escalas ya ajustadas (§9.3 b). El BPV sale de dos o más seguidas (§9.3 a).",
                    "A single run only checks the scales once adjusted (§9.3 b). The BPV comes from two or more consecutive ones (§9.3 a).",
                    "Uma só corrida apenas verifica as escalas já ajustadas (§9.3 b). O BPV sai de duas ou mais seguidas (§9.3 a).",
                ],
            ),
        )]);
    }
    let range = w::range_percent(&cpv).unwrap_or(0.0);
    let ok = r(range, 0.001) <= 0.020;
    let b = w::bpv(&cpv).unwrap_or(0.0);
    rows.push(row(
        lang,
        pick(lang, &["Rango (%)", "Range (%)", "Faixa (%)"]),
        r(range, 0.001),
        3,
        range,
        5,
    ));
    rows.push(plain(pick(lang, &WITHIN), yes_no(ok)));
    rows.extend(bpv_rows(lang, b));
    let off = t.off_target(b);
    rows.push(off_row(off));
    Ok(vec![block(lang, &BASE_VOLUME, rows).with_note_if(
        ok && r(off, 0.001) != 0.0,
        pick(
            lang,
            &[
                "Ajusta las escalas hasta el objetivo y comprueba con una corrida más, a ±0,010 % (§9.3 b y §12.2.6).",
                "Adjust the scales to the target and check with one more run, within ±0.010 % (§9.3 b and §12.2.6).",
                "Ajuste as escalas até o alvo e verifique com mais uma corrida, a ±0,010 % (§9.3 b e §12.2.6).",
            ],
        ),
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
        let bi = f.get("tipo") == "bi";
        let tank = (f.get("tipo") == "tanque")
            .then(|| read_tank(f, lang).ok())
            .flatten();
        let v = if tank.is_some() {
            Vec::new()
        } else {
            numbers(f.get("volumenes")).ok()?
        };
        let cpv: Vec<f64> = if let Some(t) = &tank {
            let short = |x: f64| crate::i18n::n(lang, x.to_string());
            t.runs
                .iter()
                .zip(t.cpv())
                .enumerate()
                .map(|(i, ([wdzb, u, l], c))| {
                    out.push(step(
                        &format!("CPV {}", i + 1),
                        &sec("MPMS 12.2.4 §12.2.3, paso 7"),
                        format!(
                            "WDzb = {} in³; SRu = {} {un}; SRl = {} {un}; {} {} {un}; {} in³/{un}",
                            fx(lang, *wdzb, 4),
                            short(*u),
                            short(*l),
                            pick(lang, &["objetivo", "target", "alvo"]),
                            short(t.target),
                            t.k,
                            un = t.unit
                        ),
                        c,
                        4,
                        "in³",
                    ));
                    c
                })
                .collect()
        } else if bi {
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
        let off_step = |t: &TankRuns, x: f64| {
            step(
                pick(
                    lang,
                    &[
                        "Diferencia con el BPV objetivo",
                        "Difference from the targeted BPV",
                        "Diferença com o BPV alvo",
                    ],
                ),
                &sec("MPMS 12.2.4 §9.3 y §12.2.7"),
                format!(
                    "{} in³; {} {} in³",
                    fx(lang, x, 4),
                    pick(lang, &["objetivo", "target", "alvo"]),
                    fx(lang, t.target * t.k, 4)
                ),
                t.off_target(x),
                5,
                "%",
            )
        };
        if let (Some(t), [only]) = (&tank, &cpv[..]) {
            out.push(off_step(t, *only));
            return Some(out);
        }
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
            w::range_percent(&cpv).ok()?,
            5,
            "%",
        ));
        let b = w::bpv(&cpv).ok()?;
        out.push(step(
            pick(
                lang,
                &[
                    "BPV: promedio de los volúmenes aceptados",
                    "BPV: average of the accepted volumes",
                    "BPV: média dos volumes aceitos",
                ],
            ),
            &sec(if tank.is_some() {
                "MPMS 12.2.4 §12.2.5 y Tabla 8"
            } else {
                "MPMS 12.2.4 §8.1.12 y Tabla 8"
            }),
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
            b / w::IN3_PER_GAL,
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
            b / w::IN3_PER_BBL,
            7,
            "bbl",
        ));
        if let Some(t) = &tank {
            out.push(off_step(t, b));
        }
        return Some(out);
    }
    let (full, input) = read_pass(f, lang).ok()?;
    let (gc, tp, pp) = (input.gc, input.tp, input.pp);
    let wall = f.get("pared");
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
    for (i, (l, fill)) in full.iter().zip(&input.fills).enumerate() {
        let k = i + 1;
        if let Some(raw) = l.ctdw_raw {
            out.push(step(
                &format!("CTDW {k}"),
                &sec("MPMS 11.4.1 §6.7"),
                format!(
                    "Tp = {} °F; Ttm = {} °F",
                    fx(lang, tp, 1),
                    fx(lang, l.ttm, 1)
                ),
                raw,
                9,
                "",
            ));
        }
        let ctstm = w::cts(l.ttm, 60.0, fill.gcm);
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
                fx(lang, l.ttm, 1),
                match l.own_gcm {
                    Some(g) => crate::i18n::n(lang, g.to_string()),
                    None => crate::i18n::n(lang, f.get("gcm").trim()),
                }
            ),
            1.0 + (l.ttm - 60.0) * fill.gcm,
            9,
            "",
        ));
        let bmva = r(l.bmv + l.sr, 0.01);
        out.push(step(
            &format!("BMVa {k}"),
            &sec("MPMS 12.2.4 §12.1"),
            format!(
                "BMV = {} in³; SR = {} in³",
                fx(lang, l.bmv, 2),
                fx(lang, l.sr, 2)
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
        let wd = r(bmva * r(l.ctdw, 1e-6) * ccts, 1e-4);
        out.push(step(
            &format!("WD {k}"),
            &sec("MPMS 12.2.4 §12.1, paso 3"),
            format!(
                "BMVa = {} in³; CTDW = {}; CCTS = {}",
                fx(lang, bmva, 2),
                fx(lang, l.ctdw, 6),
                fx(lang, ccts, 6)
            ),
            bmva * r(l.ctdw, 1e-6) * ccts,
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
    let cpsp = if input.double_wall {
        let (section, why) = if wall == "tanque" {
            (
                "MPMS 12.2.4 §10.2.2.3",
                [
                    "tanque abierto: va en 1",
                    "open tank: it is 1",
                    "tanque aberto: vale 1",
                ],
            )
        } else {
            (
                "MPMS 12.2.4 §10.2.2.2",
                [
                    "doble pared: va en 1",
                    "double wall: it is 1",
                    "parede dupla: vale 1",
                ],
            )
        };
        out.push(step(
            "CPSp",
            &sec(section),
            pick(lang, &why).to_string(),
            1.0,
            6,
            "",
        ));
        1.0
    } else {
        let (id, wt, e) = (input.id, input.wt, input.e);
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
        "bpv" if f.get("tipo") == "tanque" => {
            "API MPMS 12.2.4 (1997, R2022) §9.3, §12.2.3 a §12.2.7 y Tabla 8"
        }
        "bpv" => "API MPMS 12.2.4 (1997, R2022) §8.1.12, §9 y Tabla 8",
        gm::MODE => "API MPMS 4.9.4 (2010, R2021) §5.2 y Anexo A",
        _ if f.get("pared") == "tanque" => "API MPMS 12.2.4 (1997, R2022) §7, §10 y §12.2",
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
        "Calibración con agua, medida con medidas de prueba (waterdraw, en in³, °F y psig) o pesada en una balanza. Sin el CTDW, se calcula con MPMS 11.4.1. Con detectores externos, solo pesando el agua.",
        "Calibration with water, measured with test measures (waterdraw, in in³, °F and psig) or weighed on a scale. Without the CTDW, it is calculated with MPMS 11.4.1. With external detectors, only by weighing the water.",
        "Calibração com água, medida com medidas de prova (waterdraw, em in³, °F e psig) ou pesada em uma balança. Sem o CTDW, ele é calculado com a MPMS 11.4.1. Com detectores externos, só pesando a água.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "pasada"),
        ("pared", "simple"),
        ("tipo", "uni"),
        ("escala", "gal"),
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

/// Ejemplo 4 de §13, corrida 1: tanque abierto con dos medidas de distinto Gcm.
#[cfg(test)]
pub const EJ4: &str = "?pantalla=probador&modo=pasada&pared=tanque&tp=70.2&gc=18.6&llenados=116202.2%20-300%2070.4%200.999976%2018.6%0A115502.5%20-280%2070.6%200.999951%2026.5";
/// Ejemplo 4 de §13: BPV del tanque con las corridas 1 y 2.
#[cfg(test)]
pub const EJ4_BPV: &str = "?pantalla=probador&modo=bpv&tipo=tanque&objetivo=1000&corridas=231127.1048%201000.60%20-0.20%0A230921.0146%201000.60%200.60";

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
        // Fuera de 0 a 100 °C (300 °F) no hay CTDW: se dice por qué.
        let (f, _) = SPEC.parse_query(&without.replace("tp=86", "tp=300"));
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(t)) if t.contains("32 a 212 °F")));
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

    fn run(q: &str) -> Vec<Block> {
        let (f, p) = SPEC.parse_query(q);
        assert!(p.is_empty(), "{p:?}");
        compute(&f, Lang::Es).unwrap()
    }

    fn err(q: &str) -> String {
        let (f, _) = SPEC.parse_query(q);
        let e = compute(&f, Lang::Es).unwrap_err();
        match e {
            Problem::Bad(m) => m,
            e => crate::modules::problem_text(&SPEC, Lang::Es, &e).unwrap_or(format!("{e:?}")),
        }
    }

    fn value(b: &[Block], u: &str) -> String {
        b.iter()
            .flat_map(|b| &b.rows)
            .find(|r| r.unit == u)
            .unwrap_or_else(|| panic!("sin «{u}»"))
            .rounded
            .clone()
    }

    /// Ejemplo 4 (§13.4), tanque abierto: las tres corridas con el Gcm de cada medida, el BPV de
    /// las dos primeras y la comprobación con la tercera, tras ajustar las escalas.
    #[test]
    fn example_4_open_tank() {
        for (q, want) in [
            (EJ4, "231127,1048"),
            (
                "?modo=pasada&pared=tanque&tp=72.5&gc=18.6&llenados=116202.2%20-300%2072.6%200.999987%2018.6%0A115502.5%20-490%2072.8%200.999961%2026.5",
                "230921,0146",
            ),
            (
                "?modo=pasada&pared=tanque&tp=73.6&gc=18.6&llenados=116202.2%20-300%2073.8%200.999973%2018.6%0A115502.5%20-345%2074.0%200.999947%2026.5",
                "231064,5187",
            ),
        ] {
            assert_eq!(value(&run(q), "WDzb (in³)"), want);
        }
        let b = run(EJ4_BPV);
        // La norma los imprime a 0,1 in³: 230942,3; 230921,0; 230931,7; 0,009 %; −0,030 %.
        assert_eq!(value(&b, "CPV 1 (in³)"), "230942,3048");
        assert_eq!(value(&b, "CPV 2 (in³)"), "230921,0146");
        assert_eq!(value(&b, "Rango (%)"), "0,009");
        assert_eq!(value(&b, "Dentro de 0,020 %"), "Sí");
        assert_eq!(value(&b, "BPV (in³)"), "230931,6597");
        assert_eq!(value(&b, "BPV (gal)"), "999,704");
        assert_eq!(value(&b, "Diferencia con el objetivo (%)"), "-0,030");
        assert!(b[0].notes[0].contains("§9.3 b"));
        let b = run("?modo=bpv&tipo=tanque&objetivo=1000&corridas=231064.5187%201000.60%200.40");
        assert_eq!(value(&b, "CPV 1 (in³)"), "231018,3187");
        assert_eq!(value(&b, "Diferencia con el objetivo (%)"), "0,008");
        assert_eq!(value(&b, "Dentro de ±0,010 %"), "Sí");
        assert!(b[0].rows.iter().all(|r| !r.unit.starts_with("BPV")));
        // Con las escalas en barriles da lo mismo.
        let b = run(
            "?modo=bpv&tipo=tanque&escala=bbl&objetivo=100&corridas=970200%20100.05%200.05%0A970300%20100.05%200.05",
        );
        assert_eq!(value(&b, "CPV 2 (in³)"), "970300,0000");
        assert_eq!(value(&b, "BPV (bbl)"), "100,0052");
        // Los pasos terminan en los mismos números.
        let (f, _) = SPEC.parse_query(EJ4_BPV);
        for lang in [Lang::Es, Lang::En, Lang::Pt] {
            let st = steps(&f, lang).unwrap();
            assert_eq!(st[0].value, 230942.3048);
            assert_eq!(r(st.last().unwrap().value, 0.001), -0.030);
        }
        let (f, _) = SPEC.parse_query(EJ4);
        let st = steps(&f, Lang::En).unwrap();
        assert_eq!(st.last().unwrap().value, 231127.1048);
        let cts: Vec<&str> = st
            .iter()
            .filter(|x| x.what.ends_with("CTStm"))
            .map(|x| x.data.as_str())
            .collect();
        assert!(
            cts[0].contains("18.6") && cts[1].contains("26.5"),
            "{cts:?}"
        );
        let cps = st.iter().find(|x| x.what == "CPSp").unwrap();
        assert!(cps.section.ends_with("§10.2.2.3"));
    }

    /// El tanque se rechaza con datos incompletos y fuera de 0,020 % dice que no.
    #[test]
    fn open_tank_limits() {
        let q = |runs: &str| format!("?modo=bpv&tipo=tanque&objetivo=1000&corridas={runs}");
        assert!(err(&q("231127%201000.6")).starts_with("Cada corrida lleva tres"));
        assert!(err(&q("231127%200.6%201000")).starts_with("Cada corrida lleva tres"));
        assert_eq!(
            err("?modo=bpv&tipo=tanque&corridas=231127%201000%200"),
            "Missing(\"objetivo\")"
        );
        let b = run(&q("231000%201000%200%0A231100%201000%200"));
        assert_eq!(value(&b, "Rango (%)"), "0,043");
        assert_eq!(value(&b, "Dentro de 0,020 %"), "No");
        assert!(b[0].notes.is_empty());
        let b = run(&q("231030%201000%200"));
        assert_eq!(value(&b, "Dentro de ±0,010 %"), "No");
        // Una pasada de tanque no pide ni usa la presión.
        assert_eq!(value(&run(&format!("{EJ4}&pp=39")), "CPLp"), "1,000000");
    }

    /// Gcm por llenado: el quinto número manda sobre el campo; con 0 en el CTDW, se calcula.
    #[test]
    fn own_gcm_is_the_fifth_number() {
        let q = |line: &str| {
            format!("?modo=pasada&pared=tanque&tp=70.2&gc=18.6&gcm=26.5&llenados={line}")
        };
        let w = |line: &str| value(&run(&q(line)), "WDzb (in³)");
        let own = "116202.2%20-300%2070.4%200.999976%2018.6";
        assert_eq!(w(own), "115899,7660");
        assert_eq!(
            w("116202.2%20-300%2070.4%200.999976%2026.5"),
            w("116202.2%20-300%2070.4%200.999976")
        );
        assert_eq!(
            w("116202.2%20-300%2070.4%200%2026.5"),
            w("116202.2%20-300%2070.4")
        );
        // Con todos los Gcm en los renglones, el campo general no hace falta.
        let all = q(own).replace("&gcm=26.5", "");
        assert_eq!(value(&run(&all), "WDzb (in³)"), "115899,7660");
        assert_eq!(err(&all.replace("%2018.6", "")), "Missing(\"gcm\")");
    }

    /// Un coeficiente escrito como lo imprime la norma (0,0000265), cero o negativo es un error que
    /// dice cómo escribirlo; antes la corrección quedaba en 1 sin aviso.
    #[test]
    fn coefficients_are_in_millionths() {
        for (from, to) in [
            ("gcm=26.5", "gcm=0.0000265"),
            ("gc=18.6", "gc=0.0000186"),
            ("gc=18.6", "gc=-18.6"),
            ("gcm=26.5", "gcm=0"),
        ] {
            let m = err(&EJ1.replace(from, to));
            assert!(m.ends_with("escribe 26,5, no 0,0000265."), "{m}");
        }
        let m = err(&EJ4.replace("0.999976%2018.6", "0.999976%200.0000186"));
        assert!(m.contains("Gcm") && m.contains("×10⁻⁶"), "{m}");
    }

    /// Datos que daban un CPLp o un volumen negativos.
    #[test]
    fn impossible_passes_are_rejected() {
        assert!(err(&EJ1.replace("pp=39", "pp=400000")).contains("§10.1.2"));
        assert!(err(&EJ1.replace("pp=39", "pp=-39")).contains("no puede ser negativo"));
        assert!(err(&EJ1.replace("6931.27%20-4", "6931.27%20-7000")).contains("SR"));
        assert!(err(&EJ1.replace("tp=86", "tp=-90000")).contains("temperaturas"));
    }

    /// Ejemplo 3 (§13.3): su BPV en barriles va a 6 decimales y el del ejemplo 2 en galones a 3
    /// (Tabla 8). Las pasadas del 3 no salen aquí: su CTSp usa Ga, Gl y Td.
    #[test]
    fn bpv_decimals_follow_table_8() {
        let b = run("?modo=bpv&volumenes=3480.7671%203481.0019%203480.7750");
        assert_eq!(value(&b, "BPV (in³)"), "3480,8480");
        assert_eq!(value(&b, "BPV (gal)"), "15,0686");
        assert_eq!(value(&b, "BPV (bbl)"), "0,358776");
        assert_eq!(value(&run(EJ2_BPV), "BPV (gal)"), "183,503");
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
