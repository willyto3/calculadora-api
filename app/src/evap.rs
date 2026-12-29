//! Pantalla Pérdidas por evaporación (API MPMS 19.1, 2017, R2022): pérdida anual en reposo y de
//! trabajo de un tanque de techo fijo. Las propiedades del producto y la meteorología las escribe
//! quien calcula; la app no trae las tablas de MPMS 19.4.

use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, figures_row, fx, localize_cite, need,
    need_nonneg, need_pos, norm_problem, num, opt_pos, pick, row, step,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms19_1 as c;
use api_core::norm::Reason;

const VERTICAL: &[&str] = &["vertical"];
const HORIZONTAL: &[&str] = &["horizontal"];
const OPEN: &[&str] = &["no"];
const CYCLES: &[&str] = &["ciclos"];
const LB_KG: f64 = 0.45359237;

static FIELDS: [Field; 36] = [
    Field::choice(
        "modo",
        ["Tanque", "Tank", "Tanque"],
        &[
            ("vertical", ["Vertical", "Vertical", "Vertical"]),
            ("horizontal", ["Horizontal", "Horizontal", "Horizontal"]),
        ],
        &[],
    ),
    Field::num("dv", ["Diámetro (ft)", "Diameter (ft)", "Diâmetro (ft)"], VERTICAL),
    Field::num(
        "hs",
        ["Altura de la pared (ft)", "Shell height (ft)", "Altura do costado (ft)"],
        VERTICAL,
    ),
    Field::num(
        "hlx",
        ["Nivel máximo (ft)", "Maximum level (ft)", "Nível máximo (ft)"],
        VERTICAL,
    ),
    Field::num(
        "hln",
        ["Nivel mínimo (ft)", "Minimum level (ft)", "Nível mínimo (ft)"],
        VERTICAL,
    ),
    Field::opt(
        "hl",
        [
            "Nivel promedio (ft, opcional)",
            "Average level (ft, optional)",
            "Nível médio (ft, opcional)",
        ],
        VERTICAL,
    ),
    Field::choice(
        "techo",
        ["Techo", "Roof", "Teto"],
        &[
            ("cono", ["Cónico", "Cone", "Cônico"]),
            ("domo", ["Domo", "Dome", "Domo"]),
            ("plano", ["Plano", "Flat", "Plano"]),
        ],
        VERTICAL,
    )
    .narrow(),
    Field::opt(
        "hr",
        [
            "Altura del techo sobre la pared (ft, opcional)",
            "Roof height above the shell (ft, optional)",
            "Altura do teto sobre o costado (ft, opcional)",
        ],
        VERTICAL,
    )
    .when("techo", &["cono", "domo"])
    .wide()
    .hint([
        "Si la dejas vacía, el cono toma una pendiente de 3/4 in por 12 in y el domo un radio igual al diámetro.",
        "Left blank, a cone takes a slope of 3/4 in on 12 in and a dome a radius equal to the diameter.",
        "Se ficar vazia, o cone usa uma inclinação de 3/4 in por 12 in e o domo um raio igual ao diâmetro.",
    ]),
    Field::num("lh", ["Largo (ft)", "Length (ft)", "Comprimento (ft)"], HORIZONTAL),
    Field::num("dh", ["Diámetro (ft)", "Diameter (ft)", "Diâmetro (ft)"], HORIZONTAL),
    // Temperatura.
    Field::choice(
        "aislado",
        ["Aislamiento", "Insulation", "Isolamento"],
        &[
            (
                "no",
                [
                    "Sin aislar, o solo la pared (aprox.)",
                    "Not insulated, or shell only (approx.)",
                    "Sem isolar, ou só o costado (aprox.)",
                ],
            ),
            (
                "si",
                [
                    "Pared y techo aislados, o enterrado",
                    "Shell and roof insulated, or buried",
                    "Costado e teto isolados, ou enterrado",
                ],
            ),
            (
                "ciclos",
                [
                    "Aislado, con calentamiento por ciclos",
                    "Insulated, with heating cycles",
                    "Isolado, com aquecimento por ciclos",
                ],
            ),
        ],
        &[],
    ),
    Field::num(
        "tmax",
        [
            "Máxima diaria del ambiente (°F)",
            "Daily maximum ambient (°F)",
            "Máxima diária do ambiente (°F)",
        ],
        &[],
    ).signed()
    .when("aislado", OPEN),
    Field::num(
        "tmin",
        [
            "Mínima diaria del ambiente (°F)",
            "Daily minimum ambient (°F)",
            "Mínima diária do ambiente (°F)",
        ],
        &[],
    ).signed()
    .when("aislado", OPEN),
    Field::num(
        "sol",
        [
            "Insolación diaria (Btu/ft²)",
            "Daily insolation (Btu/ft²)",
            "Insolação diária (Btu/ft²)",
        ],
        &[],
    )
    .qty()
    .when("aislado", OPEN),
    Field::num(
        "abs",
        [
            "Absortancia de la pintura (0 a 1)",
            "Paint absorptance (0 to 1)",
            "Absortância da pintura (0 a 1)",
        ],
        &[],
    )
    .when("aislado", OPEN)
    .hint([
        "Promedios del año, de la estación del sitio o la más cercana. 1 kWh/m² son 317 Btu/ft². La absortancia por color y estado está en MPMS 19.4 §4.8.",
        "Yearly averages, from the site or the nearest station. 1 kWh/m² is 317 Btu/ft². Absorptance by color and condition is in MPMS 19.4 §4.8.",
        "Médias do ano, da estação do local ou da mais próxima. 1 kWh/m² são 317 Btu/ft². A absortância por cor e estado está na MPMS 19.4 §4.8.",
    ]),
    Field::opt(
        "tb",
        [
            "Temperatura del líquido (°F, opcional)",
            "Liquid temperature (°F, optional)",
            "Temperatura do líquido (°F, opcional)",
        ],
        &[],
    ).signed()
    .when("aislado", OPEN)
    .wide()
    .hint([
        "Mejor la medida. Vacía, se estima con el ambiente y el sol.",
        "Measured is better. Left blank, it is estimated from ambient and sun.",
        "Melhor a medida. Vazia, se estima com o ambiente e o sol.",
    ]),
    Field::num(
        "tbi",
        [
            "Temperatura del líquido (°F)",
            "Liquid temperature (°F)",
            "Temperatura do líquido (°F)",
        ],
        &[],
    ).signed()
    .when("aislado", &["si", "ciclos"]),
    Field::num(
        "nhc",
        ["Ciclos por año", "Cycles per year", "Ciclos por ano"],
        &[],
    )
    .when("aislado", CYCLES),
    Field::num(
        "tbx",
        [
            "Máxima del ciclo (°F)",
            "Cycle maximum (°F)",
            "Máxima do ciclo (°F)",
        ],
        &[],
    ).signed()
    .when("aislado", CYCLES),
    Field::num(
        "tbn",
        [
            "Mínima del ciclo (°F)",
            "Cycle minimum (°F)",
            "Mínima do ciclo (°F)",
        ],
        &[],
    ).signed()
    .when("aislado", CYCLES),
    // Producto.
    Field::choice(
        "prod",
        ["Producto", "Product", "Produto"],
        &[
            ("crudo", ["Crudo", "Crude oil", "Petróleo cru"]),
            (
                "refinado",
                [
                    "Refinado o petroquímico",
                    "Refined or petrochemical",
                    "Refinado ou petroquímico",
                ],
            ),
        ],
        &[],
    ),
    Field::num(
        "mv",
        [
            "Peso molecular del vapor (lb/lb-mol)",
            "Vapor molecular weight (lb/lb-mol)",
            "Peso molecular do vapor (lb/lb-mol)",
        ],
        &[],
    )
    .wide(),
    Field::choice(
        "pv",
        [
            "Presión de vapor verdadera",
            "True vapor pressure",
            "Pressão de vapor verdadeira",
        ],
        &[
            (
                "ab",
                [
                    "Con las constantes A y B",
                    "From constants A and B",
                    "Com as constantes A e B",
                ],
            ),
            (
                "valor",
                [
                    "Valores a la temperatura superficial",
                    "Values at the surface temperature",
                    "Valores à temperatura da superfície",
                ],
            ),
        ],
        &[],
    ),
    Field::num("a", ["A", "A", "A"], &[]).when("pv", &["ab"]),
    Field::num("b", ["B (°R)", "B (°R)", "B (°R)"], &[])
        .when("pv", &["ab"])
        .hint([
            "Son las de MPMS 19.4 §4.2 para °R y psia, según el producto.",
            "Those of MPMS 19.4 §4.2 for °R and psia, by product.",
            "São as da MPMS 19.4 §4.2 para °R e psia, conforme o produto.",
        ]),
    Field::num(
        "pva",
        [
            "A la temperatura promedio (psia)",
            "At the average temperature (psia)",
            "À temperatura média (psia)",
        ],
        &[],
    )
    .when("pv", &["valor"])
    .wide(),
    Field::opt(
        "pvx",
        [
            "A la máxima (psia, opcional)",
            "At the maximum (psia, optional)",
            "À máxima (psia, opcional)",
        ],
        &[],
    )
    .when("pv", &["valor"]),
    Field::opt(
        "pvn",
        [
            "A la mínima (psia, opcional)",
            "At the minimum (psia, optional)",
            "À mínima (psia, opcional)",
        ],
        &[],
    )
    .when("pv", &["valor"])
    .hint([
        "Primero salen las temperaturas de la superficie; con ellas se buscan estas presiones. La máxima y la mínima hacen falta si la promedio pasa de 0,1 psia, si el venteo es amplio o con ciclos.",
        "The surface temperatures come first; look these pressures up with them. The maximum and minimum are needed if the average exceeds 0.1 psia, with wide vent settings or with cycles.",
        "Primeiro saem as temperaturas da superfície; com elas se buscam estas pressões. A máxima e a mínima são necessárias se a média passa de 0,1 psia, se o respiro é amplo ou com ciclos.",
    ]),
    // Movimiento y venteos.
    Field::choice(
        "mov",
        [
            "Movimiento del año",
            "Movement in the year",
            "Movimento do ano",
        ],
        &[
            (
                "q",
                ["Barriles que pasan", "Barrels through", "Barris que passam"],
            ),
            (
                "hq",
                [
                    "Suma de las subidas de nivel",
                    "Sum of the level rises",
                    "Soma das subidas de nível",
                ],
            ),
        ],
        &[],
    ),
    Field::num("q", ["bbl por año", "bbl per year", "bbl por ano"], &[]).qty().wide().when("mov", &["q"]),
    Field::num("hq", ["ft por año", "ft per year", "ft por ano"], &[]).qty().wide().when("mov", &["hq"]),
    Field::choice(
        "junta",
        [
            "Construcción del techo y la pared",
            "Roof and shell construction",
            "Construção do teto e do costado",
        ],
        &[
            (
                "sold",
                [
                    "Soldada, cierra al gas",
                    "Welded, gas tight",
                    "Soldada, estanque ao gás",
                ],
            ),
            (
                "pern",
                [
                    "Empernada o remachada, deja fugas",
                    "Bolted or riveted, not gas tight",
                    "Parafusada ou rebitada, com fugas",
                ],
            ),
        ],
        &[],
    ),
    Field::opt(
        "pbx",
        [
            "Venteo, presión (psig, opcional)",
            "Vent pressure (psig, optional)",
            "Respiro, pressão (psig, opcional)",
        ],
        &[],
    ).when("junta", &["sold"]),
    Field::opt(
        "pbn",
        [
            "Venteo, vacío o mínima (psig, opcional)",
            "Vent vacuum or minimum (psig, optional)",
            "Respiro, vácuo ou mínima (psig, opcional)",
        ],
        &[],
    ).signed().when("junta", &["sold"]),
    Field::opt(
        "pa",
        [
            "Presión atmosférica (psia, opcional)",
            "Atmospheric pressure (psia, optional)",
            "Pressão atmosférica (psia, opcional)",
        ],
        &[],
    )
    .hint([
        "Vacíos, valen +0,03 y −0,03 psig y 14,7 psia. El mínimo sin signo cuenta como vacío; con + («+0,1») es una presión (§4.2.5). En un sitio alto escribe la presión del sitio.",
        "Left blank, they are +0.03 and −0.03 psig and 14.7 psia. A minimum with no sign counts as vacuum; with + (“+0.1”) it is a pressure (§4.2.5). At a high site, type the site pressure.",
        "Vazios, valem +0,03 e −0,03 psig e 14,7 psia. A mínima sem sinal conta como vácuo; com + («+0,1») é uma pressão (§4.2.5). Num local alto, digite a pressão do local.",
    ]),
    Field::opt(
        "wl",
        [
            "Densidad del líquido condensado (lb/gal, opcional)",
            "Condensed liquid density (lb/gal, optional)",
            "Densidade do líquido condensado (lb/gal, opcional)",
        ],
        &[],
    )
    .wide()
    .hint([
        "Para ver la pérdida también en barriles. Es la del vapor condensado, no la del producto del tanque.",
        "To see the loss in barrels too. It is that of the condensed vapor, not of the product in the tank.",
        "Para ver a perda também em barris. É a do vapor condensado, não a do produto do tanque.",
    ]),
];

fn climate(f: &ModForm) -> Result<c::Climate, Problem> {
    Ok(match f.get("aislado") {
        "si" => c::Climate::Insulated {
            bulk: need(f, "tbi")?,
        },
        "ciclos" => c::Climate::Cycles {
            bulk: need(f, "tbi")?,
            per_year: need_nonneg(f, "nhc")?,
            max: need(f, "tbx")?,
            min: need(f, "tbn")?,
        },
        _ => c::Climate::Ambient {
            max: need(f, "tmax")?,
            min: need(f, "tmin")?,
            insolation: need_nonneg(f, "sol")?,
            absorptance: need_nonneg(f, "abs")?,
            bulk: num(f, "tb", false)?,
        },
    })
}

fn temperatures(f: &ModForm, lang: Lang) -> Result<c::Temperatures, Problem> {
    c::temperatures(&climate(f)?).map_err(|e| {
        let text: T3 = if f.get("aislado") == "no" {
            [
                "Revisa el ambiente: la máxima no puede ser menor que la mínima, y la absortancia va de 0 a 1.",
                "Check the ambient data: the maximum cannot be below the minimum, and absorptance goes from 0 to 1.",
                "Confira o ambiente: a máxima não pode ser menor que a mínima, e a absortância vai de 0 a 1.",
            ]
        } else {
            [
                "La temperatura del líquido debe quedar entre la mínima y la máxima del ciclo.",
                "The liquid temperature must lie between the cycle minimum and maximum.",
                "A temperatura do líquido deve ficar entre a mínima e a máxima do ciclo.",
            ]
        };
        norm_problem(lang, &e, pick(lang, &text))
    })
}

fn input(f: &ModForm) -> Result<c::Input, Problem> {
    let tank = if f.get("modo") == "horizontal" {
        c::Tank::Horizontal {
            length: need_pos(f, "lh")?,
            diameter: need_pos(f, "dh")?,
        }
    } else {
        let diameter = need_pos(f, "dv")?;
        let hr = if f.get("techo") == "plano" {
            None
        } else {
            opt_pos(f, "hr")?
        };
        c::Tank::Vertical {
            diameter,
            shell: need_pos(f, "hs")?,
            max_level: need_pos(f, "hlx")?,
            min_level: need_nonneg(f, "hln")?,
            average_level: num(f, "hl", false)?,
            roof: match f.get("techo") {
                "plano" => c::Roof::Flat,
                "domo" => c::Roof::Dome(hr),
                // La pendiente es la altura sobre medio diámetro (Ec. 6c).
                _ => c::Roof::Cone(hr.map(|h| h / (diameter / 2.0))),
            },
        }
    };
    let climate = climate(f)?;
    let pressure = if f.get("pv") == "valor" {
        let extremes = match (num(f, "pvx", false)?, num(f, "pvn", false)?) {
            (Some(hi), Some(lo)) => Some((hi, lo)),
            (Some(_), None) => return Err(Problem::Missing("pvn")),
            (None, Some(_)) => return Err(Problem::Missing("pvx")),
            _ => None,
        };
        c::VaporPressure::Values {
            average: need_nonneg(f, "pva")?,
            extremes,
        }
    } else {
        c::VaporPressure::Constants {
            a: need(f, "a")?,
            b: need_pos(f, "b")?,
        }
    };
    let leaky = f.get("junta") == "pern";
    // Sin cierre al gas el venteo no cuenta.
    let vent = |k: &'static str| if leaky { Ok(None) } else { num(f, k, false) };
    let vent_max = vent("pbx")?.unwrap_or(c::DEFAULT_VENT);
    if vent_max < 0.0 {
        return Err(Problem::Negative("pbx"));
    }
    Ok(c::Input {
        tank,
        climate,
        pressure,
        vapor_weight: need_pos(f, "mv")?,
        crude: f.get("prod") != "refinado",
        movement: if f.get("mov") == "hq" {
            c::Movement::LevelRises(need_nonneg(f, "hq")?)
        } else {
            c::Movement::Throughput(need_nonneg(f, "q")?)
        },
        vents: c::Vents {
            max: vent_max,
            min: vent_min(f, vent("pbn")?),
            atmosphere: opt_pos(f, "pa")?.unwrap_or(c::DEFAULT_ATMOSPHERE),
            leaky,
        },
    })
}

/// Ajuste mínimo del venteo. Es casi siempre un vacío, así que un número sin signo cuenta como tal;
/// con un «+» escrito es una presión mínima, que la norma también admite (§4.2.5, PBN).
fn vent_min(f: &ModForm, x: Option<f64>) -> f64 {
    match x {
        None => -c::DEFAULT_VENT,
        Some(x) if x > 0.0 && !f.get("pbn").trim().starts_with('+') => -x,
        Some(x) => x,
    }
}

/// La pérdida, o `None` si solo falta la presión de vapor: entonces se muestran las temperaturas
/// con las que se busca.
fn loss(f: &ModForm, lang: Lang) -> Result<Option<c::Loss>, Problem> {
    let t = temperatures(f, lang)?;
    let x = match input(f) {
        Err(Problem::Missing("pva" | "a" | "b")) => return Ok(None),
        x => x?,
    };
    let deg = |v: f64| fx(lang, c::r_to_f(v), 1);
    c::loss(&x).map(Some).map_err(|e| match e.reason {
        Reason::Dimensions => norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Revisa las medidas: el nivel promedio va entre el mínimo y el máximo, ninguno pasa de la pared, y un domo no pasa de medio diámetro.",
                    "Check the dimensions: the average level lies between the minimum and the maximum, none exceeds the shell, and a dome does not exceed half the diameter.",
                    "Confira as medidas: o nível médio fica entre o mínimo e o máximo, nenhum passa do costado, e um domo não passa de meio diâmetro.",
                ],
            ),
        ),
        Reason::NeedsExtremes => norm_problem(lang, &e, &match lang {
            Lang::Es => format!(
                "Con estos datos hacen falta también las presiones de vapor a la máxima ({} °F) y a la mínima ({} °F) de la superficie.",
                deg(t.surface_max),
                deg(t.surface_min)
            ),
            Lang::En => format!(
                "With these data the vapor pressures at the surface maximum ({} °F) and minimum ({} °F) are needed too.",
                deg(t.surface_max),
                deg(t.surface_min)
            ),
            Lang::Pt => format!(
                "Com estes dados também são necessárias as pressões de vapor à máxima ({} °F) e à mínima ({} °F) da superfície.",
                deg(t.surface_max),
                deg(t.surface_min)
            ),
        }),
        Reason::Boiling => {
            let at = deg(t.surface);
            let mut m = match lang {
                Lang::Es => format!("A la temperatura de la superficie ({at} °F) la presión de vapor llega a la atmosférica: el producto hierve y esta norma no vale (§1)."),
                Lang::En => format!("At the surface temperature ({at} °F) the vapor pressure reaches atmospheric: the product boils and this standard does not apply (§1)."),
                Lang::Pt => format!("À temperatura da superfície ({at} °F) a pressão de vapor chega à atmosférica: o produto ferve e esta norma não vale (§1)."),
            };
            if f.get("aislado") == "no" {
                m += pick(
                    lang,
                    &[
                        " Si esa temperatura no puede ser, revisa el ambiente y la insolación.",
                        " If that temperature cannot be right, check the ambient data and the insolation.",
                        " Se essa temperatura não pode ser, confira o ambiente e a insolação.",
                    ],
                );
            }
            norm_problem(lang, &e, &m)
        }
        _ => norm_problem(
            lang,
            &e,
            pick(
                lang,
                &[
                    "Revisa las presiones: la de vapor promedio va entre la mínima y la máxima, y el mínimo del venteo queda bajo su máximo y sin llegar al vacío total.",
                    "Check the pressures: the average vapor pressure lies between the minimum and maximum, and the vent minimum stays below its maximum and short of full vacuum.",
                    "Confira as pressões: a de vapor média fica entre a mínima e a máxima, e a mínima do respiro fica abaixo da máxima e sem chegar ao vácuo total.",
                ],
            ),
        ),
    })
}

const TOTAL: T3 = ["Pérdida total", "Total loss", "Perda total"];
const STANDING: T3 = [
    "En reposo (respiración del tanque)",
    "Standing (tank breathing)",
    "Em repouso (respiração do tanque)",
];
const WORKING: T3 = [
    "De trabajo (al llenar)",
    "Working (when filling)",
    "De trabalho (ao encher)",
];
const SURFACE: T3 = [
    "Superficie del líquido, promedio (°F)",
    "Liquid surface, average (°F)",
    "Superfície do líquido, média (°F)",
];
const SURFACE_MAX: T3 = [
    "Superficie, máxima (°F)",
    "Surface, maximum (°F)",
    "Superfície, máxima (°F)",
];
const SURFACE_MIN: T3 = [
    "Superficie, mínima (°F)",
    "Surface, minimum (°F)",
    "Superfície, mínima (°F)",
];
const PRESSURE: T3 = [
    "Presión de vapor (psia)",
    "Vapor pressure (psia)",
    "Pressão de vapor (psia)",
];
const DENSITY: T3 = [
    "Densidad del vapor (lb/ft³)",
    "Vapor density (lb/ft³)",
    "Densidade do vapor (lb/ft³)",
];
const OUTAGE: T3 = [
    "Altura del espacio de vapor (ft)",
    "Vapor space height (ft)",
    "Altura do espaço de vapor (ft)",
];
const TURNOVERS: T3 = [
    "Rotaciones por año",
    "Turnovers per year",
    "Rotações por ano",
];
const KE: T3 = [
    "Expansión del vapor (KE)",
    "Vapor expansion (KE)",
    "Expansão do vapor (KE)",
];
const KS: T3 = [
    "Saturación del venteo (KS)",
    "Vent saturation (KS)",
    "Saturação do respiro (KS)",
];
const KN: T3 = [
    "Por rotaciones (KN)",
    "For turnovers (KN)",
    "Por rotações (KN)",
];
const KC: T3 = ["Por producto (KC)", "For product (KC)", "Por produto (KC)"];
const KB: T3 = [
    "Por ajuste del venteo (KB)",
    "For vent setting (KB)",
    "Por ajuste do respiro (KB)",
];

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let t = temperatures(f, lang)?;
    let x = loss(f, lang)?;
    let deg = |l: T3, v: f64| {
        let v = c::r_to_f(v);
        row(lang, p(l), r(v, 0.1), 1, v, 4)
    };
    let mut temps = block(
        lang,
        &["Temperaturas", "Temperatures", "Temperaturas"],
        vec![
            deg(SURFACE, t.surface),
            deg(SURFACE_MAX, t.surface_max),
            deg(SURFACE_MIN, t.surface_min),
            deg(["Vapor (°F)", "Vapor (°F)", "Vapor (°F)"], t.vapor),
            row(
                lang,
                if f.get("aislado") == "ciclos" {
                    p([
                        "Cambio del vapor por ciclo (°F)",
                        "Vapor range per cycle (°F)",
                        "Variação do vapor por ciclo (°F)",
                    ])
                } else {
                    p([
                        "Cambio diario del vapor (°F)",
                        "Daily vapor range (°F)",
                        "Variação diária do vapor (°F)",
                    ])
                },
                r(t.vapor_range, 0.1),
                1,
                t.vapor_range,
                4,
            ),
        ],
    );
    let Some(x) = x else {
        temps.notes.push(
            p([
                "Busca la presión de vapor del producto a la temperatura promedio de la superficie, o escribe sus constantes A y B, para tener la pérdida.",
                "Look up the product's vapor pressure at the average surface temperature, or type its constants A and B, to get the loss.",
                "Procure a pressão de vapor do produto à temperatura média da superfície, ou digite as constantes A e B, para ter a perda.",
            ])
            .to_string(),
        );
        return Ok(vec![temps]);
    };
    let lb = |l: T3, v: f64| {
        row(
            lang,
            &format!("{} (lb/{})", p(l), p(YEAR)),
            r(v, 1.0),
            0,
            v,
            3,
        )
    };
    let mut rows = vec![
        lb(TOTAL, x.total),
        lb(STANDING, x.standing),
        lb(WORKING, x.working),
    ];
    let kg = x.total * LB_KG;
    rows.push(row(
        lang,
        &format!("{} (kg/{})", p(TOTAL), p(YEAR)),
        r(kg, 1.0),
        0,
        kg,
        3,
    ));
    if let Some(wl) = opt_pos(f, "wl")? {
        let bbl = x.total / wl / 42.0;
        rows.push(row(
            lang,
            &format!("{} (bbl/{})", p(TOTAL), p(YEAR)),
            r(bbl, 0.1),
            1,
            bbl,
            4,
        ));
    }
    let mut main = block(
        lang,
        &[
            "Pérdida por evaporación",
            "Evaporative loss",
            "Perda por evaporação",
        ],
        rows,
    );
    main.notes.push(
        p([
            "Es una estimación del promedio anual, no una medición.",
            "It is an estimate of the yearly average, not a measurement.",
            "É uma estimativa da média anual, não uma medição.",
        ])
        .to_string(),
    );
    let ke_note = match x.expansion_by {
        c::Expansion::NoCycles => Some([
            "Aislado y sin ciclos de calentamiento: sin pérdida en reposo (§4.2.1).",
            "Insulated and with no heating cycles: no standing loss (§4.2.1).",
            "Isolado e sem ciclos de aquecimento: sem perda em repouso (§4.2.1).",
        ]),
        c::Expansion::General if x.expansion == 0.0 => Some([
            "El venteo es tan amplio que el tanque no respira: sin pérdida en reposo (§4.2.5).",
            "The vent range is wide enough that the tank does not breathe: no standing loss (§4.2.5).",
            "O respiro é tão amplo que o tanque não respira: sem perda em repouso (§4.2.5).",
        ]),
        _ => None,
    };
    let four = |l: T3, v: f64| row(lang, p(l), r(v, 1e-4), 4, v, 7);
    let mut factors = block(
        lang,
        &["De dónde sale", "Where it comes from", "De onde sai"],
        vec![
            row(lang, p(OUTAGE), r(x.outage, 0.01), 2, x.outage, 5),
            figures_row(lang, p(PRESSURE), x.vapor_pressure),
            figures_row(lang, p(DENSITY), x.vapor_density),
            four(KE, x.expansion),
            four(KS, x.saturation),
            row(lang, p(TURNOVERS), r(x.turnovers, 0.1), 1, x.turnovers, 4),
            four(KN, x.turnover_factor),
            four(KC, x.product_factor),
            four(KB, x.vent_factor),
        ],
    );
    let boils = x.extremes.is_some_and(|(hi, _)| {
        hi >= opt_pos(f, "pa")
            .ok()
            .flatten()
            .unwrap_or(c::DEFAULT_ATMOSPHERE)
    });
    if boils {
        main.notes.push(
            p([
                "A la temperatura máxima la presión de vapor llega a la atmosférica: el producto puede hervir, y para eso la norma no vale (§1).",
                "At the maximum temperature the vapor pressure reaches atmospheric: the product may boil, and the standard does not cover that (§1).",
                "À temperatura máxima a pressão de vapor chega à atmosférica: o produto pode ferver, e para isso a norma não vale (§1).",
            ])
            .to_string(),
        );
    }
    if let Some(t) = ke_note {
        factors.notes.push(p(t).to_string());
    }
    Ok(vec![main, temps, factors])
}

const YEAR: T3 = ["año", "year", "ano"];

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let s = |s: &str| localize_cite(lang, &format!("MPMS 19.1 {s}"));
    let txt = |k: &str| n(lang, f.get(k).trim());
    let t = temperatures(f, lang).ok()?;
    let x = loss(f, lang).ok()?;
    let ambient = f.get("aislado") == "no";
    let mut out = Vec::new();
    let site = format!(
        "{} / {} °F; {}; {}",
        txt("tmax"),
        txt("tmin"),
        txt("sol"),
        txt("abs")
    );
    let deg = |v: f64| c::r_to_f(v);
    let surface = |v: f64| format!("{} °F", fx(lang, deg(v), 2));
    if ambient {
        out.push(step(
            p([
                "Temperatura del líquido",
                "Liquid temperature",
                "Temperatura do líquido",
            ]),
            &s(if txt("tb").is_empty() {
                "§4.2.4, Ec. 9 a 12"
            } else {
                "§4.2.4"
            }),
            if txt("tb").is_empty() {
                site.clone()
            } else {
                format!("{} °F", txt("tb"))
            },
            deg(t.bulk),
            3,
            "°F",
        ));
        out.push(step(
            p([
                "Superficie del líquido",
                "Liquid surface",
                "Superfície do líquido",
            ]),
            &s("§4.2.4, Ec. 8b"),
            format!("{site}; {}", surface(t.bulk)),
            deg(t.surface),
            3,
            "°F",
        ));
        out.push(step(
            p([
                "Temperatura del vapor",
                "Vapor temperature",
                "Temperatura do vapor",
            ]),
            &s("§4.2.6, Ec. 20a"),
            format!("{site}; {}", surface(t.bulk)),
            deg(t.vapor),
            3,
            "°F",
        ));
        out.push(step(
            p([
                "Cambio diario del vapor",
                "Daily vapor range",
                "Variação diária do vapor",
            ]),
            &s("§4.2.5, Ec. 14a"),
            site,
            t.vapor_range,
            3,
            "°F",
        ));
    }
    let Some(x) = x else {
        return (!out.is_empty()).then_some(out);
    };
    let vertical = f.get("modo") != "horizontal";
    out.push(step(
        p(OUTAGE),
        &s(if vertical {
            "§4.2.3, Ec. 4a a 6f"
        } else {
            "§4.2.3, Ec. 4b"
        }),
        if vertical {
            {
                let level = if txt("hl").is_empty() {
                    format!("{} / {}", txt("hlx"), txt("hln"))
                } else {
                    txt("hl")
                };
                let mut d = format!("{}; {}; {level}", txt("dv"), txt("hs"));
                if f.get("techo") != "plano" && !txt("hr").is_empty() {
                    d += &format!("; {}", txt("hr"));
                }
                d
            }
        } else {
            txt("dh")
        },
        x.outage,
        4,
        "ft",
    ));
    out.push(step(
        p(PRESSURE),
        &s("§4.2.4"),
        if f.get("pv") == "valor" {
            format!("{} psia", txt("pva"))
        } else {
            format!("A = {}; B = {}; {}", txt("a"), txt("b"), surface(t.surface))
        },
        x.vapor_pressure,
        6,
        "psia",
    ));
    let pva = format!("{} psia", fx(lang, x.vapor_pressure, 5));
    out.push(step(
        p(DENSITY),
        &s("§4.2.6, Ec. 19"),
        format!("MV = {}; {pva}; {}", txt("mv"), surface(t.vapor)),
        x.vapor_density,
        8,
        "lb/ft³",
    ));
    let range = format!("{} °F", fx(lang, t.vapor_range, 3));
    let v = input(f).ok()?.vents;
    let num = |x: f64| n(lang, x.to_string());
    let vents = if v.leaky {
        format!("{} psia", num(v.atmosphere))
    } else {
        format!(
            "{} / {} psig; {} psia",
            num(v.max),
            num(v.min),
            num(v.atmosphere)
        )
    };
    out.push(step(
        p(KE),
        &s(match x.expansion_by {
            c::Expansion::NoCycles => "§4.2.1",
            c::Expansion::LowVolatility => "§4.2.5, Ec. 13b",
            c::Expansion::General => "§4.2.5, Ec. 13c",
        }),
        match x.expansion_by {
            c::Expansion::General => {
                let (hi, lo) = x.extremes.unwrap_or_default();
                format!(
                    "{range}; {}; {pva} ({} / {}); {vents}",
                    surface(t.surface),
                    fx(lang, hi, 5),
                    fx(lang, lo, 5)
                )
            }
            _ => range,
        },
        x.expansion,
        6,
        "",
    ));
    let outage = format!("{} ft", fx(lang, x.outage, 3));
    out.push(step(
        p(KS),
        &s("§4.2.4, Ec. 7"),
        format!("{pva}; {outage}"),
        x.saturation,
        6,
        "",
    ));
    out.push(step(
        p(STANDING),
        &s(if ambient {
            "§4.2.1, Ec. 2a"
        } else {
            "§4.2.1, Ec. 2b"
        }),
        format!(
            "{} ft; {outage}; KE; KS; {} lb/ft³",
            fx(lang, x.diameter, 2),
            fx(lang, x.vapor_density, 6)
        ),
        x.standing,
        3,
        &format!("lb/{}", p(YEAR)),
    ));
    let moved = if f.get("mov") == "hq" {
        format!("{} ft", txt("hq"))
    } else {
        format!("{} bbl", txt("q"))
    };
    out.push(step(
        p([
            "Volumen que empuja el vapor al llenar",
            "Volume that pushes the vapor when filling",
            "Volume que empurra o vapor ao encher",
        ]),
        &s("§4.3.2, Ec. 22a y 22b"),
        moved.clone(),
        x.displaced,
        1,
        &format!("ft³/{}", p(YEAR)),
    ));
    out.push(step(
        p(TURNOVERS),
        &s("§4.3.3, Ec. 24a y 24b"),
        moved,
        x.turnovers,
        4,
        "",
    ));
    out.push(step(
        p(KN),
        &s("§4.3.3, Ec. 23a y 23b"),
        format!("N = {}", fx(lang, x.turnovers, 3)),
        x.turnover_factor,
        6,
        "",
    ));
    out.push(step(
        p(KB),
        &s("§4.3.5"),
        format!("KN; {pva}; {vents}"),
        x.vent_factor,
        6,
        "",
    ));
    out.push(step(
        p(WORKING),
        &s("§4.3.1, Ec. 21"),
        format!(
            "{} ft³; KN; KC = {}; KB; {} lb/ft³",
            fx(lang, x.displaced, 0),
            fx(lang, x.product_factor, 2),
            fx(lang, x.vapor_density, 6)
        ),
        x.working,
        3,
        &format!("lb/{}", p(YEAR)),
    ));
    out.push(step(
        p(TOTAL),
        &s("§4.1, Ec. 1"),
        format!("{}; {}", fx(lang, x.standing, 1), fx(lang, x.working, 1)),
        x.total,
        3,
        &format!("lb/{}", p(YEAR)),
    ));
    Some(out)
}

fn cite(_f: &ModForm, _lang: Lang) -> String {
    "API MPMS 19.1 (2017, R2022) §4.1 a §4.3".to_string()
}

pub static SPEC: Spec = Spec {
    screen: Screen::Evap,
    title: [
        "Pérdidas por evaporación",
        "Evaporative losses",
        "Perdas por evaporação",
    ],
    intro: [
        "Cuánto pierde en un año un tanque de techo fijo: al respirar con el calor del día y al llenarse. No vale para techo flotante ni para producto que hierve.",
        "How much a fixed-roof tank loses in a year: by breathing with the heat of the day and by filling. Not for floating roofs or boiling product.",
        "Quanto perde em um ano um tanque de teto fixo: ao respirar com o calor do dia e ao encher. Não vale para teto flutuante nem para produto que ferve.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "vertical"),
        ("techo", "cono"),
        ("aislado", "no"),
        ("prod", "crudo"),
        ("pv", "ab"),
        ("mov", "q"),
        ("junta", "sold"),
    ],
    steps,
};

/// Ejemplo §5: diésel en Wichita.
#[cfg(test)]
pub const EX5: &str = "?pantalla=evaporacion&dv=100&hs=40&hlx=39&hln=1&tmax=67.5&tmin=45&sol=1458&abs=0.17&prod=refinado&mv=130&pv=ab&a=12.101&b=8907&q=3000000&pbx=0.03&pbn=-0.03&pa=14.0";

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

    /// §5 escrito siguiendo los rótulos de la pantalla. La norma imprime 309, 1651 y 1960 lb/año
    /// con intermedios de una a tres cifras; sin redondear da 316, 1664 y 1980.
    #[test]
    fn example_by_labels() {
        let mut f = by_labels(
            &SPEC,
            "",
            &[
                ("Diámetro", "100"),
                ("Altura de la pared", "40"),
                ("Nivel máximo", "39"),
                ("Nivel mínimo", "1"),
                ("Máxima diaria", "67,5"),
                ("Mínima diaria", "45"),
                ("Insolación", "1458"),
                ("Absortancia", "0,17"),
                ("Peso molecular", "130"),
                ("bbl por año", "3000000"),
                ("Presión atmosférica", "14"),
            ],
        );
        f.set("prod", "refinado".into());
        // Sin la presión de vapor, da las temperaturas y dice qué falta.
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!(get(&b, "Cambio diario del vapor (°F)"), "20,7");
        f.set("a", "12,101".into());
        f.set("b", "8907".into());
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Pérdida total (lb/año)"), "1980");
        assert_eq!(
            get(&b, "En reposo (respiración del tanque) (lb/año)"),
            "316"
        );
        assert_eq!(get(&b, "De trabajo (al llenar) (lb/año)"), "1664");
        assert_eq!(get(&b, "Pérdida total (kg/año)"), "898");
        assert_eq!(get(&b, OUTAGE[0]), "21,04");
        assert_eq!(get(&b, TURNOVERS[0]), "56,4");
        assert_eq!(get(&b, KB[0]), "1,0000");
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 16);
        f.set("wl", "6,1".into());
        assert_eq!(
            get(&compute(&f, Lang::Es).unwrap(), "Pérdida total (bbl/año)"),
            "7,7"
        );
    }

    #[test]
    fn volatile_product_and_insulation() {
        let q = "?dv=80&hs=36&hlx=33&hln=4&techo=domo&hr=12&tmax=88&tmin=71.5&sol=1610&abs=0.35&mv=50&a=11.32&b=5480&q=9000000&pbx=0.5&pbn=-0.3&pa=14.2";
        let b = run(q, Lang::En);
        assert_eq!(get(&b, "Standing (tank breathing) (lb/year)"), "8469");
        assert_eq!(get(&b, "Working (when filling) (lb/year)"), "281394");
        // El vacío escrito sin signo da lo mismo.
        assert_eq!(b, run(&q.replace("pbn=-0.3", "pbn=0.3"), Lang::En));
        // Con la presión de vapor escrita hacen falta los extremos.
        let v = q.replace("a=11.32&b=5480", "pv=valor&pva=3.43");
        let (f, _) = SPEC.parse_query(&v);
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(m)) if m.contains("°F")));
        // Aislado: solo trabajo.
        let b = run(
            "?dv=60&hs=30&hlx=28&hln=2&techo=plano&aislado=si&tbi=140&prod=refinado&mv=90&pv=valor&pva=0.8&q=100000",
            Lang::Es,
        );
        assert_eq!(get(&b, "En reposo (respiración del tanque) (lb/año)"), "0");
        assert!(b[2].notes[0].contains("§4.2.1"));
        // Horizontal con las subidas de nivel.
        let b = run(
            "?modo=horizontal&lh=30&dh=10&tmax=80&tmin=60&sol=1500&abs=0.6&tb=75&prod=refinado&mv=66&pv=valor&pva=5&pvx=6.1&pvn=4.2&mov=hq&hq=400&junta=pern",
            Lang::Pt,
        );
        assert_eq!(
            get(&b, "Em repouso (respiração do tanque) (lb/ano)"),
            "3070"
        );
        assert_eq!(get(&b, "De trabalho (ao encher) (lb/ano)"), "5171");
    }

    #[test]
    fn unused_and_extreme_data() {
        // Un techo plano no usa la altura, ni uno empernado los venteos.
        let q = EX5.replace("&pbx=0.03&pbn=-0.03", "");
        let flat = run(&format!("{q}&techo=plano"), Lang::Es);
        assert_eq!(flat, run(&format!("{q}&techo=plano&hr=0"), Lang::Es));
        let bolted = run(&format!("{q}&junta=pern"), Lang::Es);
        assert_eq!(bolted, run(&format!("{q}&junta=pern&pbx=-5"), Lang::Es));
        // Un producto pesado no muestra ceros.
        let b = run(&q.replace("a=12.101&b=8907", "a=10.104&b=10475"), Lang::Es);
        assert_eq!(get(&b, PRESSURE[0]), "0,00003973");
        // Si a la máxima llega a la atmosférica, avisa.
        let b = run(
            &q.replace("pv=ab&a=12.101&b=8907", "pv=valor&pva=13&pvx=16&pvn=11"),
            Lang::Es,
        );
        assert_eq!(b[0].notes.len(), 2);
    }

    #[test]
    fn problems() {
        let err = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap_err();
        assert!(matches!(
            err(&EX5.replace("hlx=39", "hlx=41")),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err(&EX5.replace("tmin=45", "tmin=80")),
            Problem::Bad(_)
        ));
        assert_eq!(err(&EX5.replace("&mv=130", "")), Problem::Missing("mv"));
        assert!(matches!(
            err(&EX5.replace("pv=ab&a=12.101&b=8907", "pv=valor&pva=14")),
            Problem::Bad(_)
        ));
    }

    /// §4.2.5: PBN es negativo si es de vacío, así que puede ser una presión. Con «+» se respeta;
    /// sin signo sigue contando como vacío.
    #[test]
    fn positive_vent_minimum() {
        let q = "?dv=100&hs=40&hlx=39&hln=1&tmax=85&tmin=65&sol=1500&abs=0.25&prod=refinado&mv=66&pv=ab&a=11.724&b=5237.3&q=1000000&pbx=0.5";
        let standing = "En reposo (respiración del tanque) (lb/año)";
        let vacuum = run(&format!("{q}&pbn=-0.1"), Lang::Es);
        assert_eq!(get(&vacuum, KE[0]), "0,1477");
        assert_eq!(get(&vacuum, standing), "81182");
        assert_eq!(vacuum, run(&format!("{q}&pbn=0.1"), Lang::Es));
        let q = format!("{q}&pbn=%2B0.1");
        let pressure = run(&q, Lang::Es);
        assert_eq!(get(&pressure, KE[0]), "0,1744");
        assert_eq!(get(&pressure, standing), "95851");
        assert_eq!(get(&pressure, "Pérdida total (lb/año)"), "546520");
        // El signo sobrevive al enlace, y el paso muestra el ajuste que se usó.
        let (f, _) = SPEC.parse_query(&q);
        assert_eq!(SPEC.parse_query(&SPEC.to_query(&f)).0, f);
        assert!(
            steps(&f, Lang::Es)
                .unwrap()
                .iter()
                .any(|x| x.what == KE[0] && x.data.contains("0,5 / 0,1 psig"))
        );
        // No puede llegar al ajuste máximo.
        let (f, _) = SPEC.parse_query(&q.replace("pbn=%2B0.1", "pbn=%2B0.5"));
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(m)) if m.contains("venteo")));
    }

    /// Una insolación mal escrita: el mensaje da la temperatura y manda a revisarla; con separador
    /// de miles, el campo dice cómo se leyó.
    #[test]
    fn wrong_insolation_is_named() {
        let (f, _) = SPEC.parse_query(&EX5.replace("sol=1458", "sol=1458000"));
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(m)) if m.contains("insolación")));
        let sol = SPEC.fields.iter().find(|x| x.key == "sol").unwrap();
        let (f, _) = SPEC.parse_query("?sol=1.458");
        assert!(sol.qty_hint(Lang::Es, &f).is_some());
    }
}
