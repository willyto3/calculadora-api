//! Tabla corta de Volumen (VCF): el CTPL en la temperatura y la densidad escritas y en sus
//! vecinas, con la presión, el grupo y la base de la pantalla. Sirve para ver cuánto cambia el
//! factor si la lectura varía un poco.
//!
//! No es una tabla de MPMS 11.1-2004 §11.1.8: cada celda se calcula al momento con §11.1.6.1 o
//! §11.1.7.1, como el resultado de la pantalla, y solo hay 5 temperaturas por 3 densidades. El
//! paso fino es el de las tablas de §11.1.8 (0,1 °F o 0,05 °C; 0,1 °API, 0,0001 de densidad
//! relativa o 0,1 kg/m³) y el paso normal, diez veces ese.

use crate::CHEVRON_ICON;
use crate::form::{self, FromResult, VcfForm, VcfResult};
use crate::i18n::{Lang, n};
use crate::modules::{T3, pick};
use api_core::calculator::{self, VcfInput};
use dioxus::prelude::*;

/// `?tabla=1` abre la tabla corta de entrada (para capturas y enlaces).
pub static OPEN_NEARBY: GlobalSignal<bool> = Signal::global(|| false);

/// Filas (temperaturas) y columnas (densidades) a cada lado del valor escrito.
const T_SIDE: i32 = 2;
const D_SIDE: i32 = 1;

/// La tabla ya calculada: rótulos de temperatura y densidad (con punto decimal) y CTPL a 5
/// decimales por fila. `None` donde la vecina queda fuera del rango de la norma.
#[derive(Debug, Clone, PartialEq)]
pub struct Nearby {
    pub temps: Vec<String>,
    pub densities: Vec<String>,
    pub cells: Vec<Vec<Option<f64>>>,
}

/// Paso de la temperatura y de la densidad: el de las tablas de §11.1.8 (`fine`) o diez veces
/// ese.
pub fn increments(t_unit: &str, kind: &str, fine: bool) -> (f64, f64) {
    let t = if t_unit == "F" { 0.1 } else { 0.05 };
    let d = if kind == "dr" { 0.0001 } else { 0.1 };
    if fine { (t, d) } else { (t * 10.0, d * 10.0) }
}

/// Decimales con los que se escribe `x` sin perder cifras, hasta 6.
fn decimals(x: f64) -> usize {
    (0..6)
        .find(|d| {
            let k = 10f64.powi(*d as i32);
            ((x * k).round() / k - x).abs() < 1e-9
        })
        .unwrap_or(6)
}

/// Rótulos de los vecinos de `center`, todos con los mismos decimales: los del valor escrito
/// (`text`) o los del paso, si tiene más.
fn labels(center: f64, text: &str, inc: f64, side: i32) -> Vec<String> {
    let typed = text.trim().split(['.', ',']).nth(1).map_or(0, str::len);
    let dec = typed.min(6).max(decimals(inc));
    (-side..=side)
        .map(|i| {
            let s = format!("{:.dec$}", center + f64::from(i) * inc);
            // Sin «-0,0».
            match s.strip_prefix('-') {
                Some(z) if z.chars().all(|c| c == '0' || c == '.') => z.to_string(),
                _ => s,
            }
        })
        .collect()
}

/// Calcula la tabla. `kind` y `value` son los de los campos de densidad tal como se ven; `f`,
/// los campos con la base resuelta, y `r`, el resultado de la pantalla. Con la densidad de
/// Gravedad API, las vecinas parten del valor sin redondear, como el resultado. `None` si el
/// resultado no sale de datos legibles.
pub fn nearby(
    f: &VcfForm,
    from: Option<&FromResult>,
    kind: &str,
    value: &str,
    r: &VcfResult,
    fine: bool,
) -> Option<Nearby> {
    let shown = form::parse_num(value)?;
    let t = form::parse_num(&f.t)?;
    let (t_inc, d_inc) = increments(&f.t_unit, kind, fine);
    let center = match from.filter(|_| f.linked) {
        Some(fr) => match kind {
            "api" => fr.r.api60,
            "dr" => fr.r.dr60,
            "d20" => fr.r.rho20,
            _ => fr.r.rho15,
        },
        None => shown,
    };
    // ρ60 de cada columna; la del centro es la del resultado, sin recalcular.
    let rho60: Vec<Option<f64>> = (-D_SIDE..=D_SIDE)
        .map(|j| {
            if j == 0 {
                return Some(r.rho60);
            }
            let x = center + f64::from(j) * d_inc;
            calculator::rho60_from_base(form::base_kind_from_key(kind), x, r.group)
                .ok()
                .filter(|b| b.converged)
                .map(|b| b.rho60)
        })
        .collect();
    let p = form::parse_num(&f.p).unwrap_or(0.0);
    let cells = (-T_SIDE..=T_SIDE)
        .map(|i| {
            rho60
                .iter()
                .map(|rho| {
                    calculator::volume_correction(&VcfInput {
                        rho60: (*rho)?,
                        group: r.group,
                        t: t + f64::from(i) * t_inc,
                        t_unit: form::temp_unit_from_key(&f.t_unit),
                        p,
                        p_unit: form::pressure_unit_from_key(&f.p_unit),
                        base: form::base_from_key(&f.base),
                    })
                    .ok()
                    .map(|v| v.ctpl_rounded)
                })
                .collect()
        })
        .collect();
    Some(Nearby {
        temps: labels(t, &f.t, t_inc, T_SIDE),
        densities: labels(shown, value, d_inc, D_SIDE),
        cells,
    })
}

const TITLE: T3 = [
    "Tabla corta alrededor de tu dato",
    "Short table around your value",
    "Tabela curta em torno do seu dado",
];
const META: T3 = [
    "Cuánto cambia el VCF si la lectura varía un poco",
    "How much the VCF changes if the reading varies a little",
    "Quanto muda o VCF se a leitura variar um pouco",
];
const STEP: T3 = ["Paso", "Step", "Passo"];
const CAPTION: T3 = [
    "CTPL (VCF) por temperatura y densidad",
    "CTPL (VCF) by temperature and density",
    "CTPL (VCF) por temperatura e densidade",
];
const NOTE: T3 = [
    "En el centro, tu resultado. Las demás celdas se calculan igual, con la misma presión, grupo y base.",
    "Your result is in the center. The other cells are computed the same way, with the same pressure, group and base.",
    "No centro, o seu resultado. As outras células são calculadas do mesmo modo, com a mesma pressão, grupo e base.",
];
const OUT: T3 = [
    "«—»: fuera del rango de la norma.",
    "“—”: outside the range of the standard.",
    "«—»: fora da faixa da norma.",
];

/// Unidad de la densidad en el encabezado de la tabla.
fn density_unit(kind: &str) -> &'static str {
    match kind {
        "api" => "°API",
        "dr" => "DR",
        _ => "kg/m³",
    }
}

/// Bloque plegado con la tabla corta y el paso a elegir.
#[component]
pub fn NearbyPanel(
    lang: Lang,
    form: VcfForm,
    from: Option<FromResult>,
    kind: String,
    value: String,
    result: VcfResult,
) -> Element {
    let mut fine = use_signal(|| false);
    let Some(tb) = nearby(&form, from.as_ref(), &kind, &value, &result, fine()) else {
        return rsx! {};
    };
    let tu = if form.t_unit == "F" { "°F" } else { "°C" };
    let du = density_unit(&kind);
    let step_label = |fine: bool| {
        let (t, d) = increments(&form.t_unit, &kind, fine);
        let num = |x: f64| n(lang, format!("{x:.*}", decimals(x)));
        format!("{} {tu} × {} {du}", num(t), num(d))
    };
    let steps = [
        ("normal", step_label(false)),
        ("fino", format!("{} (§11.1.8)", step_label(true))),
    ];
    let has_gaps = tb.cells.iter().flatten().any(Option::is_none);
    let rows: Vec<(usize, String, Vec<Option<f64>>)> = tb
        .temps
        .iter()
        .zip(&tb.cells)
        .enumerate()
        .map(|(i, (t, c))| (i, n(lang, t), c.clone()))
        .collect();
    let (mid_t, mid_d) = (T_SIDE as usize, D_SIDE as usize);
    rsx! {
        details { class: "nearby", open: OPEN_NEARBY(),
            summary {
                span { class: "disc-text",
                    span { class: "disc-title", "{pick(lang, &TITLE)}" }
                    span { class: "disc-meta", "{pick(lang, &META)}" }
                }
                span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
            }
            label { "{pick(lang, &STEP)}"
                select {
                    value: if fine() { "fino" } else { "normal" },
                    onchange: move |e| fine.set(e.value() == "fino"),
                    for (k, text) in steps {
                        option { value: k, selected: (k == "fino") == fine(), "{text}" }
                    }
                }
            }
            table { class: "nearby-table",
                caption { class: "sr-only", "{pick(lang, &CAPTION)}" }
                thead {
                    tr {
                        th { scope: "col", "{tu} \\ {du}" }
                        for (j , d) in tb.densities.iter().enumerate() {
                            th { scope: "col", class: if j == mid_d { "on" }, "{n(lang, d)}" }
                        }
                    }
                }
                tbody {
                    for (i , t , cells) in rows {
                        tr {
                            th { scope: "row", class: if i == mid_t { "on" }, "{t}" }
                            for (j , c) in cells.into_iter().enumerate() {
                                td { class: if i == mid_t && j == mid_d { "center" },
                                    match c {
                                        Some(x) => n(lang, form::fmt_factor(x)),
                                        None => "—".to_string(),
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "hint", "{pick(lang, &NOTE)}" }
            if has_gaps {
                p { class: "hint", "{pick(lang, &OUT)}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(kind: &str, value: &str, group: &str, t: &str, t_unit: &str, fine: bool) -> Nearby {
        let f = VcfForm {
            linked: false,
            kind: kind.into(),
            value: value.into(),
            group: group.into(),
            t: t.into(),
            t_unit: t_unit.into(),
            ..VcfForm::default()
        }
        .effective(None);
        let r = f.compute(None).unwrap();
        nearby(&f, None, kind, value, &r, fine).unwrap()
    }

    /// Con el paso fino, la tabla cae en los renglones y columnas de las tablas de muestra de
    /// MPMS 11.1-2004 §11.1.8: tres celdas por tabla (esquina de arriba, centro y esquina de
    /// abajo). Las demás celdas de las muestras se comprobaron aparte, sin traerlas al repo.
    #[test]
    fn fine_step_matches_sample_tables_of_11_1_8() {
        let cases = [
            (
                "6A",
                "api",
                "95.3",
                "crudo",
                "122.2",
                ["0.94481", "0.94458", "0.94435"],
            ),
            (
                "6B",
                "api",
                "95.3",
                "producto",
                "122.2",
                ["0.94426", "0.94403", "0.94381"],
            ),
            (
                "6D",
                "api",
                "35.3",
                "lubricante",
                "122.2",
                ["0.97431", "0.97421", "0.97411"],
            ),
            (
                "24A",
                "dr",
                "0.9253",
                "crudo",
                "107.2",
                ["0.98113", "0.98105", "0.98097"],
            ),
            (
                "24B",
                "dr",
                "0.9253",
                "producto",
                "107.2",
                ["0.98044", "0.98036", "0.98028"],
            ),
            (
                "24D",
                "dr",
                "0.9253",
                "lubricante",
                "107.2",
                ["0.98217", "0.98209", "0.98202"],
            ),
            (
                "54A",
                "d15",
                "925.3",
                "crudo",
                "41.10",
                ["0.98124", "0.98117", "0.98111"],
            ),
            (
                "54B",
                "d15",
                "925.3",
                "producto",
                "41.10",
                ["0.98055", "0.98048", "0.98040"],
            ),
            (
                "54D",
                "d15",
                "925.3",
                "lubricante",
                "41.10",
                ["0.98227", "0.98220", "0.98213"],
            ),
            (
                "60A",
                "d20",
                "925.3",
                "crudo",
                "41.10",
                ["0.98489", "0.98482", "0.98475"],
            ),
            (
                "60B",
                "d20",
                "925.3",
                "producto",
                "41.10",
                ["0.98429", "0.98422", "0.98414"],
            ),
            (
                "60D",
                "d20",
                "925.3",
                "lubricante",
                "41.10",
                ["0.98566", "0.98560", "0.98553"],
            ),
        ];
        for (name, kind, value, group, t, want) in cases {
            let unit = if matches!(kind, "api" | "dr") {
                "F"
            } else {
                "C"
            };
            let tb = table(kind, value, group, t, unit, true);
            let got = [tb.cells[0][0], tb.cells[2][1], tb.cells[4][2]]
                .map(|c| form::fmt_factor(c.unwrap()));
            assert_eq!(got, want, "tabla {name}");
        }
    }

    /// Comprobación completa contra las tablas de muestra: solo corre donde está el archivo
    /// (no va en el repo). `TABLAS_11_1_8=/ruta cargo test`.
    #[test]
    fn fine_step_against_every_sample_cell() {
        let Ok(path) = std::env::var("TABLAS_11_1_8") else {
            return;
        };
        let mut n = 0;
        for l in std::fs::read_to_string(path).unwrap().lines() {
            let c: Vec<&str> = l.split('\t').collect();
            let tb = table(c[1], c[2], c[3], c[4], c[5], true);
            for (row, want) in tb.cells.iter().zip(c[6].split(';')) {
                for (x, w) in row.iter().zip(want.split(',')) {
                    assert_eq!(form::fmt_factor(x.unwrap()), w, "{l}");
                    n += 1;
                }
            }
        }
        println!("{n} celdas");
    }

    #[test]
    fn center_is_the_result_and_labels_follow_the_step() {
        let tb = table("api", "33.2", "crudo", "100", "F", false);
        assert_eq!(tb.temps, ["98", "99", "100", "101", "102"]);
        assert_eq!(tb.densities, ["32.2", "33.2", "34.2"]);
        let tb = table("d15", "850", "producto", "30.25", "C", false);
        assert_eq!(tb.temps, ["29.25", "29.75", "30.25", "30.75", "31.25"]);
        assert_eq!(tb.densities, ["849", "850", "851"]);
        let tb = table("dr", "0,8602", "crudo", "0.1", "F", true);
        assert_eq!(tb.temps, ["-0.1", "0.0", "0.1", "0.2", "0.3"]);
        assert_eq!(tb.densities, ["0.8601", "0.8602", "0.8603"]);
        // Más caliente, menos volumen a la base; en el centro, el CTPL de la pantalla.
        let f = VcfForm {
            linked: false,
            kind: "d15".into(),
            value: "850".into(),
            p: "500".into(),
            ..VcfForm::default()
        }
        .effective(None);
        let r = f.compute(None).unwrap();
        let tb = nearby(&f, None, "d15", "850", &r, false).unwrap();
        assert_eq!(tb.cells[2][1], Some(r.vcf.ctpl_rounded));
        for j in 0..3 {
            for i in 1..5 {
                assert!(tb.cells[i][j] < tb.cells[i - 1][j]);
            }
        }
    }

    /// En el borde del rango (MPMS 11.1 §11.1.2.3) las vecinas de afuera quedan vacías, sin
    /// extrapolar: 150 °C es la temperatura más alta y 100 °API, la mayor gravedad de crudo.
    #[test]
    fn neighbors_outside_the_range_are_empty() {
        let tb = table("d15", "850", "crudo", "150", "C", false);
        assert!(tb.cells[2].iter().all(Option::is_some));
        assert!(tb.cells[3].iter().chain(&tb.cells[4]).all(Option::is_none));
        let tb = table("api", "100", "crudo", "60", "F", false);
        assert!(
            tb.cells
                .iter()
                .all(|r| r[0].is_some() && r[1].is_some() && r[2].is_none())
        );
    }

    /// Con la densidad de Gravedad API, el centro usa la ρ60 sin redondear y los rótulos, el
    /// valor que se ve.
    #[test]
    fn linked_density_keeps_the_unrounded_center() {
        let obs = form::ObservedForm::default();
        let base = obs.compute().unwrap();
        let fr = FromResult {
            reading: api_core::calculator::ReadingKind::Api,
            r: base.clone(),
            group: api_core::Group::Crude,
        };
        let f = VcfForm::default().effective(Some(&fr));
        let r = f.compute(Some(&fr)).unwrap();
        let (k, v, _) = fr.shown();
        let tb = nearby(&f, Some(&fr), k, &v, &r, false).unwrap();
        assert_eq!(tb.densities, ["31.0", "32.0", "33.0"]);
        assert_eq!(tb.cells[2][1], Some(r.vcf.ctpl_rounded));
    }

    #[test]
    fn panel_in_three_languages() {
        #[component]
        fn P(lang: Lang) -> Element {
            let f = VcfForm {
                linked: false,
                kind: "api".into(),
                value: "33.2".into(),
                t: "100".into(),
                t_unit: "F".into(),
                ..VcfForm::default()
            }
            .effective(None);
            let result = f.compute(None).unwrap();
            rsx! {
                NearbyPanel { lang, form: f, from: None, kind: "api".to_string(), value: "33.2".to_string(), result }
            }
        }
        for (lang, words) in [
            (
                Lang::Es,
                ["Tabla corta alrededor de tu dato", "1 °F × 1 °API", "34,2"],
            ),
            (
                Lang::En,
                [
                    "Short table around your value",
                    "0.1 °F × 0.1 °API (§11.1.8)",
                    "34.2",
                ],
            ),
            (
                Lang::Pt,
                ["Tabela curta em torno do seu dado", "1 °F × 1 °API", "34,2"],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(P, PProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in words {
                assert!(html.contains(w), "{lang:?}: falta «{w}» en {html}");
            }
            assert_eq!(html.matches("<td").count(), 15);
        }
    }
}
