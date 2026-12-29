//! Pantalla Carga a camión (API MPMS 18.2, 2016): volumen neto de crudo que pasa de un tanque de
//! producción a un camión, medido con niveles o con medidor, y su incertidumbre.

use crate::conv::Row;
use crate::form::{FormError, Screen};
use crate::i18n::{Lang, error_text, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, localize_cite, need, need_nonneg,
    need_pos, norm_problem, num, pick, row, step,
};
use crate::steps::Step;
use api_core::mpms11_1::{OutOfRange, RangeError};
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms18_2 as c;
use api_core::norm::Reason;

const STATIC: &[&str] = &["estatico"];
const DYNAMIC: &[&str] = &["dinamico"];

/// Los campos de ±, para avisar los que quedaron vacíos.
const DELTAS: [&str; 8] = ["dl", "dlt", "div", "dmf", "dapi", "dt", "dp", "dsw"];

static FIELDS: [Field; 23] = [
    Field::choice(
        "modo",
        ["Cómo se mide", "How it is measured", "Como se mede"],
        &[
            (
                "estatico",
                [
                    "Con niveles del tanque (estático)",
                    "With tank levels (static)",
                    "Com níveis do tanque (estático)",
                ],
            ),
            (
                "dinamico",
                [
                    "Con medidor (dinámico)",
                    "With a meter (dynamic)",
                    "Com medidor (dinâmico)",
                ],
            ),
        ],
        &[],
    ),
    // Estático.
    Field::num(
        "lo",
        ["Nivel antes de cargar", "Level before loading", "Nível antes de carregar"],
        STATIC,
    ),
    Field::num(
        "lc",
        ["Nivel después de cargar", "Level after loading", "Nível depois de carregar"],
        STATIC,
    ),
    Field::num(
        "lt",
        [
            "Tabla de aforo (bbl por unidad de nivel)",
            "Capacity table (bbl per unit of level)",
            "Tabela de arqueação (bbl por unidade de nível)",
        ],
        STATIC,
    ),
    Field::opt(
        "ltc",
        [
            "Tabla en el nivel final (opcional)",
            "Table at the final level (optional)",
            "Tabela no nível final (opcional)",
        ],
        STATIC,
    ),
    Field::opt("dl", ["± de cada nivel", "± of each level", "± de cada nível"], STATIC),
    Field::opt("dlt", ["± de la tabla", "± of the table", "± da tabela"], STATIC).hint([
        "Niveles y tabla en la misma unidad: ft con bbl/ft, o cm con bbl/cm. Ejemplo: 10 ft 1 1/4 in son 10,1042 ft.",
        "Levels and table in the same unit: ft with bbl/ft, or cm with bbl/cm. For example, 10 ft 1 1/4 in is 10.1042 ft.",
        "Níveis e tabela na mesma unidade: ft com bbl/ft, ou cm com bbl/cm. Exemplo: 10 ft 1 1/4 in são 10,1042 ft.",
    ]),
    Field::opt(
        "lw",
        [
            "Nivel de agua libre (opcional)",
            "Free water level (optional)",
            "Nível de água livre (opcional)",
        ],
        STATIC,
    ),
    Field::opt(
        "dlw",
        [
            "± del agua libre (opcional)",
            "± of the free water (optional)",
            "± da água livre (opcional)",
        ],
        STATIC,
    )
    .hint([
        "Sin agua, el nivel es 0, pero esa lectura también tiene su ±: vacío, toma el de los niveles.",
        "With no water the level is 0, but that reading has its ± too: left blank, it takes the one of the levels.",
        "Sem água, o nível é 0, mas essa leitura também tem o seu ±: vazio, toma o dos níveis.",
    ]),
    // Dinámico.
    Field::num(
        "ivo",
        [
            "Medidor antes de cargar (bbl)",
            "Meter before loading (bbl)",
            "Medidor antes de carregar (bbl)",
        ],
        DYNAMIC,
    ).qty(),
    Field::num(
        "ivc",
        [
            "Medidor después de cargar (bbl)",
            "Meter after loading (bbl)",
            "Medidor depois de carregar (bbl)",
        ],
        DYNAMIC,
    ).qty(),
    Field::opt(
        "div",
        ["± de cada lectura (bbl)", "± of each reading (bbl)", "± de cada leitura (bbl)"],
        DYNAMIC,
    )
    .wide(),
    Field::num(
        "mf",
        ["Factor del medidor (MF)", "Meter factor (MF)", "Fator do medidor (MF)"],
        DYNAMIC,
    ),
    Field::opt("dmf", ["± del MF", "± of the MF", "± do MF"], DYNAMIC),
    // Los dos.
    Field::num(
        "api",
        ["°API a 60 °F", "°API at 60 °F", "°API a 60 °F"],
        &[],
    ),
    Field::opt("dapi", ["± de la °API", "± of the °API", "± da °API"], &[]),
    Field::num(
        "t",
        [
            "Temperatura promedio (°F)",
            "Average temperature (°F)",
            "Temperatura média (°F)",
        ],
        &[],
    ).signed(),
    Field::opt(
        "dt",
        ["± de la temperatura (°F)", "± of the temperature (°F)", "± da temperatura (°F)"],
        &[],
    ),
    Field::opt(
        "p",
        [
            "Presión promedio (psig, opcional)",
            "Average pressure (psig, optional)",
            "Pressão média (psig, opcional)",
        ],
        &[],
    ),
    Field::opt(
        "dp",
        ["± de la presión (psig)", "± of the pressure (psig)", "± da pressão (psig)"],
        &[],
    ),
    Field::num(
        "sw",
        [
            "Agua y sedimento (% vol)",
            "Sediment and water (% vol)",
            "Água e sedimento (% vol)",
        ],
        &[],
    ),
    Field::opt(
        "dsw",
        ["± del S&W (% vol)", "± of the S&W (% vol)", "± do S&W (% vol)"],
        &[],
    )
    .hint([
        "Los ± salen del certificado, de la hoja de datos o de la división mínima de cada equipo.",
        "Each ± comes from the certificate, the data sheet or the smallest division of the device.",
        "Os ± saem do certificado, da folha de dados ou da menor divisão de cada equipamento.",
    ]),
    Field::opt(
        "meta",
        [
            "± máximo del neto (%, opcional)",
            "Maximum ± of the net (%, optional)",
            "± máximo do volume líquido (%, opcional)",
        ],
        &[],
    )
    .wide(),
];

fn delta(f: &ModForm, k: &'static str) -> Result<f64, Problem> {
    match num(f, k, false)? {
        Some(x) if x < 0.0 => Err(Problem::Negative(k)),
        x => Ok(x.unwrap_or(0.0)),
    }
}

fn volume(f: &ModForm) -> Result<c::Volume, Problem> {
    let u = c::Uncertain::new;
    if f.get("modo") == "dinamico" {
        let d = delta(f, "div")?;
        return Ok(c::Volume::Dynamic {
            opening: u(need_nonneg(f, "ivo")?, d),
            closing: u(need_nonneg(f, "ivc")?, d),
            meter_factor: u(need_pos(f, "mf")?, delta(f, "dmf")?),
        });
    }
    let (dl, dt) = (delta(f, "dl")?, delta(f, "dlt")?);
    let table = need_pos(f, "lt")?;
    let table_opening = u(table, dt);
    let closing_table = match num(f, "ltc", false)? {
        Some(x) if x <= 0.0 => return Err(Problem::NotPositive("ltc")),
        x => u(x.unwrap_or(table), dt),
    };
    let dw = if f.get("dlw").trim().is_empty() {
        dl
    } else {
        delta(f, "dlw")?
    };
    Ok(c::Volume::Static {
        opening: u(need_nonneg(f, "lo")?, dl),
        table_opening,
        closing: u(need_nonneg(f, "lc")?, dl),
        table_closing: closing_table,
        water: u(delta(f, "lw")?, dw),
        // El agua está en el fondo, bajo el nivel final.
        table_water: closing_table,
    })
}

fn delivery(f: &ModForm, lang: Lang) -> Result<c::Delivery, Problem> {
    let v = volume(f)?;
    if let Err(e) = c::gross_volume(&v) {
        let t: T3 = if f.get("modo") == "dinamico" {
            [
                "La lectura después de cargar debe ser mayor que la de antes.",
                "The reading after loading must be greater than the one before.",
                "A leitura depois de carregar deve ser maior que a de antes.",
            ]
        } else {
            [
                "Con esos niveles no queda volumen cargado: revisa los niveles y el agua libre.",
                "Those levels leave no loaded volume: check the levels and the free water.",
                "Com esses níveis não sobra volume carregado: confira os níveis e a água livre.",
            ]
        };
        return Err(norm_problem(lang, &e, pick(lang, &t)));
    }
    let u = c::Uncertain::new;
    let sw = need_nonneg(f, "sw")?;
    if sw >= 100.0 {
        return Err(Problem::Bad(
            pick(
                lang,
                &[
                    "El agua y sedimento debe ser menor que 100 %.",
                    "Sediment and water must be below 100 %.",
                    "A água e sedimento deve ser menor que 100 %.",
                ],
            )
            .to_string(),
        ));
    }
    let x = c::Conditions {
        api60: u(need(f, "api")?, delta(f, "dapi")?),
        t_f: u(need(f, "t")?, delta(f, "dt")?),
        p_psig: u(delta(f, "p")?, delta(f, "dp")?),
        sw: u(sw, delta(f, "dsw")?),
    };
    c::delivery(&v, &x).map_err(|e| match &e.reason {
        // El volumen y los demás datos ya se revisaron: solo queda que redondee a cero.
        Reason::NoVolume => norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "El volumen cargado redondea a 0,00 bbl: revisa las lecturas.",
                    "The loaded volume rounds to 0.00 bbl: check the readings.",
                    "O volume carregado arredonda para 0,00 bbl: confira as leituras.",
                ],
            ),
        ),
        // Los rangos de MPMS 11.1 ya tienen su texto, con su sección.
        reason => {
            let range = match reason {
                Reason::Range(r) => r.clone(),
                _ => RangeError::InvalidReading,
            };
            let text = error_text(lang, &FormError::Range(OutOfRange(range)));
            norm_problem(lang, &e, &text)
        }
    })
}

/// «valor ± incertidumbre», redondeado y sin redondear.
fn pm(lang: Lang, label: &str, x: c::Uncertain, d: usize) -> Row {
    let inc = 10f64.powi(-(d as i32));
    // Con espacio duro, el ± no se separa de su número al partir la línea.
    let text = |v: f64, e: f64, d: usize| n(lang, format!("{v:.d$} ±\u{a0}{e:.d$}"));
    Row {
        unit: label.to_string(),
        rounded: text(r(x.value, inc), r(x.delta, inc), d),
        raw: text(x.value, x.delta, d + 3),
    }
}

const NET: T3 = [
    "Volumen neto (NSV, bbl)",
    "Net volume (NSV, bbl)",
    "Volume líquido (NSV, bbl)",
];
const NET_PCT: T3 = [
    "± del neto (%)",
    "± of the net (%)",
    "± do volume líquido (%)",
];
const GROSS_S: T3 = [
    "Bruto observado (GOV, bbl)",
    "Gross observed (GOV, bbl)",
    "Bruto observado (GOV, bbl)",
];
const GROSS_D: T3 = [
    "Bruto del medidor (GV, bbl)",
    "Gross metered (GV, bbl)",
    "Bruto do medidor (GV, bbl)",
];
const GSV: T3 = [
    "Bruto a 60 °F y 0 psig (GSV, bbl)",
    "Gross at 60 °F and 0 psig (GSV, bbl)",
    "Bruto a 60 °F e 0 psig (GSV, bbl)",
];

fn percent(x: c::Uncertain) -> f64 {
    x.delta / x.value * 100.0
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let x = delivery(f, lang)?;
    let dynamic = f.get("modo") == "dinamico";
    let e = percent(x.nsv);
    let mut net = block(
        lang,
        &["Entrega", "Delivery", "Entrega"],
        vec![
            pm(lang, p(NET), x.nsv, 2),
            row(lang, p(NET_PCT), r(e, 0.01), 2, e, 5),
            pm(lang, p(GSV), x.gsv, 2),
            pm(
                lang,
                if dynamic { p(GROSS_D) } else { p(GROSS_S) },
                x.gross,
                2,
            ),
        ],
    );
    match num(f, "meta", false)? {
        Some(m) if m <= 0.0 => return Err(Problem::NotPositive("meta")),
        Some(m) => {
            let limit = n(lang, f.get("meta").trim());
            let exact = fx(lang, e, 4);
            net.notes.push(match (lang, e <= m) {
                (Lang::Es, true) => format!("Cumple el máximo de ± {limit} %."),
                (Lang::Es, false) => format!("Pasa del máximo de ± {limit} %: {exact} %."),
                (Lang::En, true) => format!("Within the ± {limit} % maximum."),
                (Lang::En, false) => format!("Exceeds the ± {limit} % maximum: {exact} %."),
                (Lang::Pt, true) => format!("Dentro do máximo de ± {limit} %."),
                (Lang::Pt, false) => format!("Passa do máximo de ± {limit} %: {exact} %."),
            });
        }
        None => {}
    }
    // §13.2 toma el valor absoluto: un nivel que sube es el del camión, no el del tanque.
    let rises = !dynamic
        && matches!(volume(f)?, c::Volume::Static { opening, table_opening, closing, table_closing, .. }
            if closing.value * table_closing.value > opening.value * table_opening.value);
    let net = net.with_note_if(
        rises,
        p([
            "El nivel subió: se toma como medido en el camión. Si es el tanque, los niveles están cambiados.",
            "The level rose: it is taken as measured in the truck. If it is the tank, the levels are swapped.",
            "O nível subiu: entende-se que foi medido no caminhão. Se é o tanque, os níveis estão trocados.",
        ]),
    );
    let wet = matches!(volume(f)?, c::Volume::Static { water, closing, .. }
        if water.value > 0.0 && water.value >= closing.value);
    let net = net.with_note_if(
        wet,
        p([
            "El agua libre llega al nivel final: pudo salir agua con el crudo. Debe quedar al menos 4 in bajo la salida (§8).",
            "The free water reaches the final level: water may have left with the crude. It should stay at least 4 in below the outlet (§8).",
            "A água livre chega ao nível final: pode ter saído água com o petróleo. Deve ficar ao menos 4 in abaixo da saída (§8).",
        ]),
    );
    let blank = SPEC
        .visible(f)
        .iter()
        .any(|x| DELTAS.contains(&x.key) && f.get(x.key).trim().is_empty());
    let net = net.with_note_if(
        blank,
        p([
            "Un ± vacío cuenta como cero: el ± del neto sale menor de lo real.",
            "A blank ± counts as zero: the ± of the net comes out smaller than it is.",
            "Um ± vazio conta como zero: o ± do volume líquido sai menor que o real.",
        ]),
    );
    let mut out = vec![net];
    if x.nsv.delta > 0.0 {
        let s = x.shares;
        let one = |t: T3, v: f64| row(lang, p(t), r(v * 100.0, 0.1), 1, v * 100.0, 3);
        out.push(block(
            lang,
            &[
                "Qué pesa más en el ± del neto (%)",
                "What weighs most in the ± of the net (%)",
                "O que mais pesa no ± do volume líquido (%)",
            ],
            vec![
                one(
                    ["Volumen medido", "Measured volume", "Volume medido"],
                    s.volume,
                ),
                one(
                    [
                        "Temperatura (CTL)",
                        "Temperature (CTL)",
                        "Temperatura (CTL)",
                    ],
                    s.ctl,
                ),
                one(["Presión (CPL)", "Pressure (CPL)", "Pressão (CPL)"], s.cpl),
                one(
                    [
                        "Agua y sedimento (CSW)",
                        "Sediment and water (CSW)",
                        "Água e sedimento (CSW)",
                    ],
                    s.csw,
                ),
            ],
        ));
    }
    out.push(block(
        lang,
        &[
            "Densidad y factores",
            "Density and factors",
            "Densidade e fatores",
        ],
        vec![
            pm(
                lang,
                p([
                    "Densidad a 60 °F (kg/m³)",
                    "Density at 60 °F (kg/m³)",
                    "Densidade a 60 °F (kg/m³)",
                ]),
                x.rho60,
                2,
            ),
            pm(lang, "CTL", x.ctl, 5),
            pm(lang, "CPL", x.cpl, 5),
            pm(lang, "CSW", x.csw, 5),
        ],
    ));
    Ok(out)
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let x = delivery(f, lang).ok()?;
    let s = localize_cite(lang, "MPMS 18.2 §13.2 y Anexo B");
    let txt = |k: &str| {
        let v = f.get(k).trim();
        n(lang, if v.is_empty() { "0" } else { v })
    };
    let dynamic = f.get("modo") == "dinamico";
    let gross = if dynamic {
        format!("{}; {}; MF = {}", txt("ivo"), txt("ivc"), txt("mf"))
    } else {
        let mut d = format!("{}; {}; {}", txt("lo"), txt("lc"), txt("lt"));
        if !f.get("ltc").trim().is_empty() {
            d += &format!("; {}", txt("ltc"));
        }
        if !f.get("lw").trim().is_empty() {
            d += &format!("; {} {}", p(["agua", "water", "água"]), txt("lw"));
        }
        d
    };
    let gross_d = if dynamic {
        format!("± {}; ± {}", txt("div"), txt("dmf"))
    } else {
        let mut d = format!("± {}; ± {}", txt("dl"), txt("dlt"));
        if !f.get("dlw").trim().is_empty() {
            d += &format!("; {} ± {}", p(["agua", "water", "água"]), txt("dlw"));
        }
        d
    };
    let t = format!("T = {} ± {} °F", txt("t"), txt("dt"));
    let api = format!("°API = {} ± {}", txt("api"), txt("dapi"));
    let press = format!("P = {} ± {} psig", txt("p"), txt("dp"));
    let sw = format!("S&W = {} ± {} %", txt("sw"), txt("dsw"));
    let name = if dynamic { p(GROSS_D) } else { p(GROSS_S) };
    let pm_name = |t: &str| format!("± {}", t);
    let rel = |u: c::Uncertain| fx(lang, percent(u), 4);
    Some(vec![
        step(name, &s, gross, x.gross.value, 5, "bbl"),
        step(&pm_name(name), &s, gross_d, x.gross.delta, 5, "bbl"),
        step(
            p(["CTL, crudo", "CTL, crude", "CTL, petróleo cru"]),
            &localize_cite(lang, "MPMS 11.1-2004 §11.1.6.1"),
            format!("{api}; {t}"),
            x.ctl.value,
            8,
            "",
        ),
        step("± CTL", &s, format!("{api}; {t}"), x.ctl.delta, 8, ""),
        step(
            p(["CPL, crudo", "CPL, crude", "CPL, petróleo cru"]),
            &localize_cite(lang, "MPMS 11.1-2004 §11.1.6.1"),
            format!("{api}; {t}; {press}"),
            x.cpl.value,
            8,
            "",
        ),
        step(
            "± CPL",
            &s,
            format!("{api}; {t}; {press}"),
            x.cpl.delta,
            8,
            "",
        ),
        step("CSW", &s, sw.clone(), x.csw.value, 6, ""),
        step(
            p(GSV),
            &s,
            format!("{}; CTL; CPL", fx(lang, x.gross.value, 5)),
            x.gsv.value,
            5,
            "bbl",
        ),
        step(
            p(NET),
            &s,
            format!("{}; CSW", fx(lang, r(x.gsv.value, 0.01), 2)),
            x.nsv.value,
            5,
            "bbl",
        ),
        step(
            &pm_name(p(NET)),
            &s,
            format!(
                "{}: {}; CTL: {}; CPL: {}; CSW: {} %",
                p(["volumen", "volume", "volume"]),
                rel(x.gross),
                rel(x.ctl),
                rel(x.cpl),
                rel(x.csw)
            ),
            x.nsv.delta,
            5,
            "bbl",
        ),
    ])
}

fn cite(_f: &ModForm, _lang: Lang) -> String {
    "API MPMS 18.2 (2016) §13.2 y Anexo B; CTL, CPL: MPMS 11.1-2004".to_string()
}

pub static SPEC: Spec = Spec {
    screen: Screen::Truck,
    title: [
        "Carga de crudo a camión",
        "Crude oil loading to truck",
        "Carga de petróleo em caminhão",
    ],
    intro: [
        "Volumen neto que pasa de un tanque de producción a un camión y cuánto puede variar por los equipos de medida. Solo crudo.",
        "Net volume moved from a lease tank to a truck and how much it can vary because of the measuring devices. Crude oil only.",
        "Volume líquido que passa de um tanque de produção a um caminhão e quanto pode variar pelos equipamentos de medição. Só petróleo cru.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[("modo", "estatico")],
    steps,
};

/// Ejemplo 1 (§13.2), con el nivel final de 10 ft 1 1/4 in.
#[cfg(test)]
pub const EX1: &str = "?pantalla=camion&modo=estatico&lo=19&lc=10.104167&lt=20&dl=0.010417&dlt=0.010417&api=42.5&dapi=0.1&t=48&dt=0.5&p=5.5&dp=0.2&sw=0.20&dsw=0.02";
/// Ejemplo 2 (§13.2).
#[cfg(test)]
pub const EX2: &str = "?pantalla=camion&modo=dinamico&ivo=106474.26&ivc=106650.92&div=0.01&mf=1.0013&dmf=0.0015&api=48.5&dapi=0.1&t=82.5&dt=0.5&p=44.2&dp=0.2&sw=0.20&dsw=0.02";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::by_labels;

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
        compute(&f, lang).unwrap()
    }

    /// Ejemplo 1 escrito siguiendo los rótulos de la pantalla.
    #[test]
    fn example_1_by_labels() {
        let f = by_labels(
            &SPEC,
            "estatico",
            &[
                ("Nivel antes", "19"),
                ("Nivel después", "10,104167"),
                ("Tabla de aforo", "20"),
                ("± de cada nivel", "0,010417"),
                ("± de la tabla", "0,010417"),
                ("°API a 60", "42,5"),
                ("± de la °API", "0,1"),
                ("Temperatura promedio", "48"),
                ("± de la temperatura", "0,5"),
                ("Presión promedio", "5,5"),
                ("± de la presión", "0,2"),
                ("Agua y sedimento", "0,20"),
                ("± del S&W", "0,02"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, NET[0]), "178,66 ±\u{a0}0,43");
        assert_eq!(get(&b, GSV[0]), "179,02 ±\u{a0}0,43");
        assert_eq!(get(&b, GROSS_S[0]), "177,92 ±\u{a0}0,42");
        assert_eq!(get(&b, NET_PCT[0]), "0,24");
        assert_eq!(get(&b, "CTL"), "1,00619 ±\u{a0}0,00033");
        assert_eq!(get(&b, "Densidad a 60 °F (kg/m³)"), "812,41 ±\u{a0}0,47");
        assert!(b[0].notes.is_empty());
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 10);
    }

    #[test]
    fn example_2_and_target() {
        let b = run(EX2, Lang::En);
        assert_eq!(get(&b, NET[1]), "174.38 ±\u{a0}0.28");
        assert_eq!(get(&b, GSV[1]), "174.73 ±\u{a0}0.28");
        assert_eq!(get(&b, GROSS_D[1]), "176.89 ±\u{a0}0.27");
        assert_eq!(get(&b, NET_PCT[1]), "0.16");
        assert_eq!(get(&b, "CPL"), "1.00030 ±\u{a0}0.00002");
        let b = run(&format!("{EX2}&meta=0.2"), Lang::Es);
        assert_eq!(b[0].notes, ["Cumple el máximo de ± 0,2 %."]);
        let b = run(&format!("{EX1}&meta=0.2"), Lang::Es);
        assert_eq!(b[0].notes, ["Pasa del máximo de ± 0,2 %: 0,2418 %."]);
    }

    /// Sin los ±, da las cantidades y avisa; el agua libre se descuenta.
    #[test]
    fn blanks_and_problems() {
        let q = "?lo=19&lc=10&lt=20&api=42.5&t=60&sw=0";
        let b = run(q, Lang::Es);
        assert_eq!(get(&b, NET[0]), "180,00 ±\u{a0}0,00");
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].notes.len(), 1);
        let b = run(
            "?lo=10&lc=19&lt=20&dl=0.01&dlt=0.01&api=42.5&dapi=0.1&t=60&dt=0.5&dp=0.2&sw=0&dsw=0.1",
            Lang::Es,
        );
        assert!(b[0].notes[0].starts_with("El nivel subió"));
        let b = run(&format!("{q}&lw=0.5"), Lang::Es);
        assert_eq!(get(&b, GROSS_S[0]), "170,00 ±\u{a0}0,00");
        let err = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap_err();
        assert_eq!(err("?lo=19&lc=10&lt=20&t=60&sw=0"), Problem::Missing("api"));
        assert!(matches!(
            err("?lo=10&lc=10&lt=20&api=42.5&t=60&sw=0"),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err("?lo=19&lc=10&lt=20&api=42.5&t=400&sw=0"),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err("?modo=dinamico&ivo=9&ivc=1&mf=1&api=42.5&t=60&sw=0"),
            Problem::Bad(_)
        ));
    }

    /// Sin volumen a 0,01 bbl hay un mensaje, no un NaN; y el agua hasta el nivel final avisa.
    #[test]
    fn tiny_volume_and_high_water() {
        let q = EX2
            .replace("ivo=106474.26", "ivo=1")
            .replace("ivc=106650.92", "ivc=1.004");
        let (f, _) = SPEC.parse_query(&q);
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(m)) if m.contains("0,00 bbl")));
        assert!(steps(&f, Lang::Es).is_none());
        let q = "?lo=12&lc=3&lt=20&api=42&t=80&sw=0.1";
        let wet = |lw: &str| {
            run(&format!("{q}&lw={lw}"), Lang::Es)[0]
                .notes
                .iter()
                .any(|x| x.contains("4 in"))
        };
        assert!(wet("3.5") && wet("3"));
        assert!(!wet("1") && !wet("0"));
    }
}
