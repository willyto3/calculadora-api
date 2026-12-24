//! Pantalla Probador: volumen base de un probador por extracción de agua (API MPMS 12.2.4), en
//! unidades USC (in³, °F, psig), con dos modos: una pasada (llenados de las medidas de prueba)
//! y el BPV con la repetibilidad de las pasadas o viajes aceptados.

use crate::form::Screen;
use crate::i18n::Lang;
use crate::modules::{
    Block, Field, Kind, ModForm, Problem, Spec, block, lines, need, num, numbers, pick, plain, row,
};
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
    }
}

static FIELDS: [Field; 12] = [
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
            "Uno por medida de prueba: volumen base (in³), lectura de la escala con su signo (in³), temperatura del agua (°F) y CTDW (de MPMS 11.2.3).",
            "One per test measure: base volume (in³), scale reading with its sign (in³), water temperature (°F) and CTDW (from MPMS 11.2.3).",
            "Um por medida de prova: volume base (in³), leitura da escala com sinal (in³), temperatura da água (°F) e CTDW (da MPMS 11.2.3).",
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

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    if f.get("modo") == "bpv" {
        return bpv(f, lang);
    }
    let fills = lines(f.get("llenados"))?;
    if fills.is_empty() {
        return Err(Problem::Missing("llenados"));
    }
    if fills.iter().any(|l| l.len() != 4) {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "Cada llenado lleva cuatro números: BMV, SR, Ttm y CTDW.",
                    "Each fill takes four numbers: BMV, SR, Ttm and CTDW.",
                    "Cada enchimento leva quatro números: BMV, SR, Ttm e CTDW.",
                ],
            )
            .to_string(),
        ));
    }
    let gcm = need(f, "gcm")? * 1e-6;
    let double = f.get("pared") == "doble";
    let (id, wt, e) = if double {
        (0.0, 1.0, 1.0)
    } else {
        (need(f, "id")?, need(f, "wt")?, need(f, "e")?)
    };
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
        tp: need(f, "tp")?,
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
        each.push(row(lang, &format!("BMVa {k} (in³)"), x.bmva, 2, x.bmva, 2));
        each.push(row(lang, &format!("CCTS {k}"), x.ccts, 6, x.ccts, 6));
        each.push(row(lang, &format!("WD {k} (in³)"), x.wd, 4, x.wd, 4));
    }
    Ok(vec![
        block(lang, &["Llenados", "Fills", "Enchimentos"], each),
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
    if bi {
        let out: Vec<f64> = v.iter().step_by(2).copied().collect();
        let back: Vec<f64> = v.iter().skip(1).step_by(2).copied().collect();
        if let (Some(a), Some(b)) = (w::range_percent(&out), w::range_percent(&back)) {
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
    rows.push(plain(
        pick(
            lang,
            &["Dentro de 0,020 %", "Within 0.020 %", "Dentro de 0,020 %"],
        ),
        pick(
            lang,
            if r(range, 0.001) <= 0.020 {
                &["Sí", "Yes", "Sim"]
            } else {
                &["No", "No", "Não"]
            },
        )
        .to_string(),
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

fn cite(f: &ModForm, _lang: Lang) -> String {
    if f.get("modo") == "bpv" {
        "API MPMS 12.2.4 (1997, R2022) §8.1.12, §9 y Tabla 8".to_string()
    } else {
        "API MPMS 12.2.4 (1997, R2022) §7, §10 y §12.1".to_string()
    }
}

pub static SPEC: Spec = Spec {
    screen: Screen::Prover,
    title: [
        "Volumen base del probador",
        "Base prover volume",
        "Volume base do provador",
    ],
    intro: [
        "Calibración por extracción de agua (waterdraw), en in³, °F y psig. El CTDW de cada llenado se toma de MPMS 11.2.3.",
        "Waterdraw calibration, in in³, °F and psig. Each fill's CTDW comes from MPMS 11.2.3.",
        "Calibração por extração de água (waterdraw), em in³, °F e psig. O CTDW de cada enchimento vem da MPMS 11.2.3.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[("modo", "pasada"), ("pared", "simple"), ("tipo", "uni")],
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
    }

    #[test]
    fn bad_fills_and_link() {
        let (f, p) = SPEC.parse_query("?modo=pasada&llenados=1%202&tp=x");
        assert_eq!(p, vec!["tp"]);
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
    }
}
