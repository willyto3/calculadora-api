//! Pantalla Masa por presión (API MPMS 16.2, 1994, R2012): densidad, nivel y masa de un tanque
//! vertical con sensores de presión hidrostática (HTG), y la exactitud de la masa.

use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, localize_cite, need, need_nonneg,
    need_pos, num, opt_pos, pick, row, step,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms16_2 as c;

const MASS: &[&str] = &["masa"];
const ACC: &[&str] = &["exactitud"];

static FIELDS: [Field; 23] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            (
                "masa",
                [
                    "Densidad, nivel y masa",
                    "Density, level and mass",
                    "Densidade, nível e massa",
                ],
            ),
            (
                "exactitud",
                [
                    "Exactitud de la masa",
                    "Accuracy of the mass",
                    "Exatidão da massa",
                ],
            ),
        ],
        &[],
    ),
    Field::choice(
        "up",
        ["Presiones en", "Pressures in", "Pressões em"],
        &[
            ("pa", ["Pa", "Pa", "Pa"]),
            ("kpa", ["kPa", "kPa", "kPa"]),
            ("mbar", ["mbar", "mbar", "mbar"]),
            ("bar", ["bar", "bar", "bar"]),
            ("inh2o", ["in H₂O (68 °F)", "in H₂O (68 °F)", "in H₂O (68 °F)"]),
            ("psi", ["psig", "psig", "psig"]),
        ],
        MASS,
    )
    .hint([
        "Manométricas. Con Pa, kPa, mbar o bar todo va en m, m³, kg/m³ y kg; con in H₂O o psig, en ft, ft³, lb/ft³ y lb.",
        "Gauge. With Pa, kPa, mbar or bar everything is in m, m³, kg/m³ and kg; with in H₂O or psig, in ft, ft³, lb/ft³ and lb.",
        "Manométricas. Com Pa, kPa, mbar ou bar tudo vai em m, m³, kg/m³ e kg; com in H₂O ou psig, em ft, ft³, lb/ft³ e lb.",
    ]),
    Field::num(
        "p1",
        [
            "Presión cerca del fondo (P1)",
            "Pressure near the bottom (P1)",
            "Pressão perto do fundo (P1)",
        ],
        MASS,
    )
    .qty_when("up", &["pa"])
    .wide(),
    Field::choice(
        "dens",
        [
            "La densidad sale de",
            "Density comes from",
            "A densidade sai de",
        ],
        &[
            (
                "p2",
                ["Un segundo sensor (P2)", "A second sensor (P2)", "Um segundo sensor (P2)"],
            ),
            ("dato", ["Un valor escrito", "A typed value", "Um valor digitado"]),
        ],
        MASS,
    ),
    Field::num(
        "p2",
        ["Presión del sensor intermedio (P2)", "Middle sensor pressure (P2)", "Pressão do sensor intermediário (P2)"],
        MASS,
    )
    .qty_when("up", &["pa"])
    .when("dens", &["p2"]),
    Field::num(
        "h",
        ["Altura de P1 a P2 (H)", "Height from P1 to P2 (H)", "Altura de P1 a P2 (H)"],
        MASS,
    )
    .when("dens", &["p2"]),
    Field::num(
        "d",
        [
            "Densidad a la temperatura del tanque",
            "Density at tank temperature",
            "Densidade à temperatura do tanque",
        ],
        MASS,
    )
    .when("dens", &["dato"])
    .wide(),
    Field::choice(
        "techo",
        ["Encima del líquido", "Above the liquid", "Acima do líquido"],
        &[
            (
                "fijo",
                [
                    "Techo fijo, con sensor de vapor (P3)",
                    "Fixed roof, with a vapor sensor (P3)",
                    "Teto fixo, com sensor de vapor (P3)",
                ],
            ),
            (
                "flotante",
                [
                    "Techo flotante o sin P3",
                    "Floating roof or no P3",
                    "Teto flutuante ou sem P3",
                ],
            ),
        ],
        MASS,
    ),
    Field::num(
        "p3",
        ["Presión del vapor (P3)", "Vapor pressure (P3)", "Pressão do vapor (P3)"],
        MASS,
    ).signed()
    .qty_when("up", &["pa"])
    .when("techo", &["fijo"]),
    Field::num(
        "ht",
        ["Altura de P1 a P3 (Ht)", "Height from P1 to P3 (Ht)", "Altura de P1 a P3 (Ht)"],
        MASS,
    )
    .when("techo", &["fijo"]),
    Field::opt(
        "dv",
        [
            "Densidad del vapor (opcional)",
            "Vapor density (optional)",
            "Densidade do vapor (opcional)",
        ],
        MASS,
    )
    .when("techo", &["fijo"]),
    Field::opt(
        "wr",
        [
            "Masa del techo (opcional)",
            "Roof mass (optional)",
            "Massa do teto (opcional)",
        ],
        MASS,
    ).qty()
    .when("techo", &["flotante"]),
    Field::opt(
        "da",
        [
            "Densidad del aire (opcional)",
            "Air density (optional)",
            "Densidade do ar (opcional)",
        ],
        MASS,
    ),
    Field::opt(
        "g",
        [
            "Gravedad local (opcional)",
            "Local gravity (optional)",
            "Gravidade local (opcional)",
        ],
        MASS,
    )
    .hint([
        "Vacías: aire de 1,2 kg/m³ (0,074914 lb/ft³), como el ejemplo de la norma; vapor igual al aire; gravedad estándar de 9,80665 m/s² (32,17405 ft/s²). La gravedad local cambia la masa casi en la misma proporción.",
        "Left blank: air at 1.2 kg/m³ (0.074914 lb/ft³), as in the standard's example; vapor equal to air; standard gravity of 9.80665 m/s² (32.17405 ft/s²). Local gravity changes the mass almost in proportion.",
        "Vazias: ar de 1,2 kg/m³ (0,074914 lb/ft³), como o exemplo da norma; vapor igual ao ar; gravidade padrão de 9,80665 m/s² (32,17405 ft/s²). A gravidade local muda a massa quase na mesma proporção.",
    ]),
    Field::opt(
        "hb",
        [
            "Altura de P1 sobre la referencia HTG (Hb, opcional)",
            "P1 height above the HTG reference (Hb, optional)",
            "Altura de P1 sobre a referência HTG (Hb, opcional)",
        ],
        MASS,
    ),
    Field::opt(
        "ho",
        [
            "De la referencia de aforo a la HTG (Ho, opcional)",
            "From the gauge reference to the HTG one (Ho, optional)",
            "Da referência de arqueação à HTG (Ho, opcional)",
        ],
        MASS,
    ).signed(),
    Field::choice(
        "uv",
        [
            "Volúmenes de la tabla en",
            "Table volumes in",
            "Volumes da tabela em",
        ],
        &[
            ("ft3", ["ft³", "ft³", "ft³"]),
            ("bbl", ["bbl", "bbl", "bbl"]),
        ],
        MASS,
    )
    .when("up", &["inh2o", "psi"]),
    Field::opt(
        "v",
        [
            "Volumen de la tabla al nivel (V, opcional)",
            "Table volume at the level (V, optional)",
            "Volume da tabela no nível (V, opcional)",
        ],
        MASS,
    ).qty(),
    Field::opt(
        "yb",
        [
            "Volumen por debajo de P1 (Yb, opcional)",
            "Volume below P1 (Yb, optional)",
            "Volume abaixo de P1 (Yb, opcional)",
        ],
        MASS,
    ).qty(),
    Field::opt(
        "vw",
        [
            "Agua libre (VW, opcional)",
            "Free water (VW, optional)",
            "Água livre (VW, opcional)",
        ],
        MASS,
    ).qty()
    .hint([
        "Primero sale el nivel; con él se lee V en la tabla de aforo y sale la masa. V y Yb van corregidos por la temperatura de la lámina (B.3).",
        "The level comes first; read V in the capacity table with it and the mass follows. V and Yb are corrected for the shell temperature (B.3).",
        "Primeiro sai o nível; com ele se lê V na tabela de arqueação e sai a massa. V e Yb vão corrigidos pela temperatura do costado (B.3).",
    ]),
    // Exactitud.
    Field::num(
        "ep",
        [
            "Exactitud de P1 (± % de la lectura)",
            "P1 accuracy (± % of reading)",
            "Exatidão de P1 (± % da leitura)",
        ],
        ACC,
    )
    .wide(),
    Field::num(
        "ea",
        [
            "Exactitud del área o de la tabla de aforo (± %)",
            "Area or capacity table accuracy (± %)",
            "Exatidão da área ou da tabela de arqueação (± %)",
        ],
        ACC,
    )
    .wide(),
    Field::opt(
        "eg",
        [
            "Exactitud de la gravedad local (± %, opcional)",
            "Local gravity accuracy (± %, optional)",
            "Exatidão da gravidade local (± %, opcional)",
        ],
        ACC,
    )
    .wide(),
];

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

fn unit(f: &ModForm) -> c::Pressure {
    match f.get("up") {
        "pa" => c::Pressure::Pa,
        "mbar" => c::Pressure::Mbar,
        "bar" => c::Pressure::Bar,
        "inh2o" => c::Pressure::InH2O,
        "psi" => c::Pressure::Psig,
        _ => c::Pressure::KPa,
    }
}

/// Unidades de longitud, área, volumen, densidad y masa del sistema elegido.
fn units(u: c::Pressure) -> [&'static str; 4] {
    if u.is_si() {
        ["m", "m²", "kg/m³", "kg"]
    } else {
        ["ft", "ft²", "lb/ft³", "lb"]
    }
}

fn opt_nonneg(f: &ModForm, k: &'static str) -> Result<Option<f64>, Problem> {
    match num(f, k, false)? {
        Some(x) if x < 0.0 => Err(Problem::Negative(k)),
        x => Ok(x),
    }
}

fn reading(f: &ModForm) -> Result<c::Reading, Problem> {
    let u = unit(f);
    Ok(c::Reading {
        unit: u,
        p1: need_pos(f, "p1")?,
        density: if f.get("dens") == "dato" {
            c::Density::Manual(need_pos(f, "d")?)
        } else {
            c::Density::Sensors {
                p2: need(f, "p2")?,
                h: need_pos(f, "h")?,
            }
        },
        vapor: if f.get("techo") == "flotante" {
            None
        } else {
            Some(c::Vapor {
                p3: need(f, "p3")?,
                ht: need_pos(f, "ht")?,
                dv: opt_nonneg(f, "dv")?,
            })
        },
        g: opt_pos(f, "g")?.unwrap_or(u.standard_gravity()),
        air: opt_nonneg(f, "da")?.unwrap_or(u.example_air()),
        hb: num(f, "hb", false)?.unwrap_or(0.0),
        ho: num(f, "ho", false)?.unwrap_or(0.0),
    })
}

/// El mensaje de cada problema.
fn problem(lang: Lang, e: c::Problem) -> Problem {
    bad(
        lang,
        match e {
            c::Problem::Data => [
                "Revisa las presiones y las alturas: P1 debe ser mayor que P2, y ninguna altura puede ser negativa.",
                "Check the pressures and heights: P1 must be greater than P2, and no height can be negative.",
                "Confira as pressões e as alturas: P1 deve ser maior que P2, e nenhuma altura pode ser negativa.",
            ],
            c::Problem::LightLiquid => [
                "La densidad del líquido debe ser mayor que la del vapor o el aire: revisa la unidad.",
                "The liquid density must be greater than that of the vapor or air: check the unit.",
                "A densidade do líquido deve ser maior que a do vapor ou do ar: confira a unidade.",
            ],
            c::Problem::P2Uncovered => [
                "El líquido no cubre el sensor P2, así que su densidad no vale: escribe la última densidad medida (§5.3).",
                "The liquid does not cover sensor P2, so its density is not valid: type the last measured density (§5.3).",
                "O líquido não cobre o sensor P2, então a densidade não vale: digite a última densidade medida (§5.3).",
            ],
            c::Problem::Level => [
                "Con esos datos el nivel no queda entre los sensores P1 y P3: revisa las presiones y la altura Ht.",
                "With those values the level is not between sensors P1 and P3: check the pressures and the height Ht.",
                "Com esses dados o nível não fica entre os sensores P1 e P3: confira as pressões e a altura Ht.",
            ],
            c::Problem::Volumes => [
                "Revisa los volúmenes: V debe ser mayor que Yb, y el agua libre no puede pasar de Yb.",
                "Check the volumes: V must be greater than Yb, and free water cannot exceed Yb.",
                "Confira os volumes: V deve ser maior que Yb, e a água livre não pode passar de Yb.",
            ],
            c::Problem::Roof => [
                "La masa del techo pasa de la del líquido: revísala.",
                "The roof mass exceeds that of the liquid: check it.",
                "A massa do teto passa da do líquido: confira.",
            ],
        },
    )
}

fn level(f: &ModForm, lang: Lang) -> Result<(c::Reading, c::Level), Problem> {
    let x = reading(f)?;
    let l = c::level(&x).map_err(|e| problem(lang, e))?;
    Ok((x, l))
}

/// La masa, si se escribió el volumen de la tabla.
fn mass(f: &ModForm, lang: Lang, x: &c::Reading) -> Result<Option<(c::Tank, c::Mass)>, Problem> {
    let Some(v) = opt_pos(f, "v")? else {
        return Ok(None);
    };
    let k = if !x.unit.is_si() && f.get("uv") == "bbl" {
        c::FT3_PER_BBL
    } else {
        1.0
    };
    let t = c::Tank {
        volume: v * k,
        heel: opt_nonneg(f, "yb")?.unwrap_or(0.0) * k,
        water: opt_nonneg(f, "vw")?.unwrap_or(0.0) * k,
        roof: if f.get("techo") == "flotante" {
            opt_nonneg(f, "wr")?.unwrap_or(0.0)
        } else {
            0.0
        },
    };
    c::mass(x, &t)
        .map(|m| Some((t, m)))
        .map_err(|e| problem(lang, e))
}

fn accuracy(f: &ModForm) -> Result<f64, Problem> {
    let (p, a) = (need_nonneg(f, "ep")?, need_nonneg(f, "ea")?);
    let g = opt_nonneg(f, "eg")?.unwrap_or(0.0);
    c::accuracy(p, g, a).ok_or(Problem::Negative("ep"))
}

/// Avisos sobre datos que calculan pero no parecen medidas: el que manda va primero.
fn warnings(lang: Lang, x: &c::Reading, l: &c::Level) -> Vec<String> {
    let mut out = Vec::new();
    if l.barely_covers_p2(x) {
        out.push(
            pick(
                lang,
                &[
                    "El nivel sale casi a la altura del sensor P2. Si el líquido no lo cubre, esta densidad no vale: escribe la última medida (§5.3).",
                    "The level comes out almost at sensor P2. If the liquid does not cover it, this density is not valid: type the last measured one (§5.3).",
                    "O nível sai quase na altura do sensor P2. Se o líquido não o cobre, esta densidade não vale: digite a última medida (§5.3).",
                ],
            )
            .to_string(),
        );
    }
    let si = x.unit.is_si();
    // En la Tierra la gravedad se aparta menos de 0,5 % de la estándar; el tope es criterio nuestro.
    let g = x.unit.standard_gravity();
    if (x.g / g - 1.0).abs() > 0.005 {
        let g = if si {
            format!("{} m/s²", fx(lang, g, 5))
        } else {
            format!("{} ft/s²", fx(lang, g, 5))
        };
        out.push(match lang {
            Lang::Es => {
                format!("La gravedad se aleja más de 0,5 % de la estándar ({g}): revisa la unidad.")
            }
            Lang::En => format!(
                "Gravity is more than 0.5 % away from the standard one ({g}): check the unit."
            ),
            Lang::Pt => {
                format!("A gravidade se afasta mais de 0,5 % da padrão ({g}): confira a unidade.")
            }
        });
    }
    let (lo, hi) = x.unit.density_limits();
    if !(lo..=hi).contains(&l.density) {
        let range = format!(
            "{} – {} {}",
            fx(lang, lo, 1),
            fx(lang, hi, 1),
            if si { "kg/m³" } else { "lb/ft³" }
        );
        let cite = localize_cite(lang, "MPMS 11.1-2004 §11.1.6.2");
        out.push(match lang {
            Lang::Es => format!("Densidad fuera del rango de crudos y productos ({range}, {cite}): revisa las unidades y las alturas."),
            Lang::En => format!("Density outside the range of crudes and products ({range}, {cite}): check the units and heights."),
            Lang::Pt => format!("Densidade fora da faixa de petróleos e produtos ({range}, {cite}): confira as unidades e as alturas."),
        });
    }
    out
}

const DENSITY: T3 = ["Densidad", "Density", "Densidade"];
const LEVEL: T3 = ["Nivel", "Level", "Nível"];
const PRODUCT: T3 = ["Masa del producto", "Product mass", "Massa do produto"];
const IN_AIR: T3 = [
    "Masa aparente en aire",
    "Apparent mass in air",
    "Massa aparente no ar",
];
const AREA: T3 = ["Área equivalente", "Equivalent area", "Área equivalente"];
const HEAD: T3 = [
    "Masa sobre P1 (Mt)",
    "Mass above P1 (Mt)",
    "Massa sobre P1 (Mt)",
];
const HEEL: T3 = [
    "Masa por debajo de P1 (Mb)",
    "Mass below P1 (Mb)",
    "Massa abaixo de P1 (Mb)",
];
const ACCURACY: T3 = [
    "Exactitud de la masa (± %)",
    "Accuracy of the mass (± %)",
    "Exatidão da massa (± %)",
];

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    if f.get("modo") == "exactitud" {
        let e = accuracy(f)?;
        return Ok(vec![block(
            lang,
            &["Exactitud", "Accuracy", "Exatidão"],
            vec![row(lang, p(ACCURACY), r(e, 0.01), 2, e, 5)],
        )]);
    }
    let (x, l) = level(f, lang)?;
    let [ul, ua, ud, um] = units(x.unit);
    let (dd, di) = if x.unit.is_si() { (1, 0.1) } else { (3, 1e-3) };
    let mut out = Vec::new();
    let m = mass(f, lang, &x)?;
    if let Some((_, m)) = m {
        let one = |t: T3, v: f64| row(lang, &format!("{} ({um})", p(t)), r(v, 1.0), 0, v, 3);
        out.push(block(
            lang,
            &["Masa", "Mass", "Massa"],
            vec![one(PRODUCT, m.mass), one(IN_AIR, m.in_air)],
        ));
    }
    let mut b = block(
        lang,
        &["Densidad y nivel", "Density and level", "Densidade e nível"],
        vec![
            row(
                lang,
                &format!("{} ({ud})", p(DENSITY)),
                r(l.density, di),
                dd,
                l.density,
                dd + 3,
            ),
            row(
                lang,
                &format!("{} ({ul})", p(LEVEL)),
                r(l.level, 1e-3),
                3,
                l.level,
                6,
            ),
        ],
    );
    if m.is_none() {
        b.notes.push(
            p([
                "Busca en la tabla de aforo el volumen a este nivel y escríbelo en V para tener la masa.",
                "Look up the volume at this level in the capacity table and type it in V to get the mass.",
                "Procure na tabela de arqueação o volume neste nível e digite-o em V para ter a massa.",
            ])
            .to_string(),
        );
    }
    out.push(b);
    if let Some((t, m)) = m {
        let one = |t: T3, v: f64| row(lang, &format!("{} ({um})", p(t)), r(v, 1.0), 0, v, 3);
        let mut rows = vec![
            row(
                lang,
                &format!("{} ({ua})", p(AREA)),
                r(m.area, 1e-3),
                3,
                m.area,
                6,
            ),
            one(HEAD, m.head),
            one(HEEL, m.heel),
        ];
        if t.roof > 0.0 {
            rows.push(one(
                [
                    "Techo flotante, se resta",
                    "Floating roof, deducted",
                    "Teto flutuante, subtrai-se",
                ],
                t.roof,
            ));
        }
        let mut b = block(
            lang,
            &["De dónde sale", "Where it comes from", "De onde sai"],
            rows,
        );
        if x.vapor.is_none() {
            b.notes.push(
                p(if f.get("wr").trim().is_empty() {
                    [
                        "Sin la masa del techo: si es flotante, este resultado la incluye. Escríbela para restarla (A.8).",
                        "Without the roof mass: if it is a floating roof, this result includes it. Type it to deduct it (A.8).",
                        "Sem a massa do teto: se é flutuante, este resultado a inclui. Digite-a para subtraí-la (A.8).",
                    ]
                } else {
                    [
                    "Cerca del fondo el techo flotante se apoya en sus patas y deja de pesar sobre el líquido: ahí este cálculo no vale (A.8).",
                    "Near the bottom the floating roof rests on its legs and stops loading the liquid: this calculation does not hold there (A.8).",
                    "Perto do fundo o teto flutuante se apoia nas pernas e deixa de pesar sobre o líquido: aí este cálculo não vale (A.8).",
                    ]
                })
                .to_string(),
            );
        }
        out.push(b);
    }
    // Junto al primer resultado, antes de las notas de siempre.
    out[0].notes.splice(0..0, warnings(lang, &x, &l));
    Ok(out)
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let s = |s: &str| localize_cite(lang, &format!("MPMS 16.2 Apéndice A, {s}"));
    let txt = |k: &str| n(lang, f.get(k).trim());
    if f.get("modo") == "exactitud" {
        let e = accuracy(f).ok()?;
        return Some(vec![step(
            p([
                "Las exactitudes juntas, como errores independientes",
                "The accuracies together, as independent errors",
                "As exatidões juntas, como erros independentes",
            ]),
            &s("A.10"),
            if txt("eg").is_empty() {
                format!("{} %; {} %", txt("ep"), txt("ea"))
            } else {
                format!("{} %; {} %; {} %", txt("ep"), txt("ea"), txt("eg"))
            },
            e,
            5,
            "%",
        )]);
    }
    let (x, l) = level(f, lang).ok()?;
    let m = mass(f, lang, &x).ok()?;
    let [ul, ua, ud, um] = units(x.unit);
    let g = format!("g = {}", fx(lang, x.g, 5));
    let da = format!("DA = {}", n(lang, x.air.to_string()));
    let mut out = Vec::new();
    if let c::Density::Sensors { .. } = x.density {
        out.push(step(
            p([
                "Densidad con la diferencia entre P1 y P2",
                "Density from the difference between P1 and P2",
                "Densidade com a diferença entre P1 e P2",
            ]),
            &s("A.3"),
            format!(
                "P1 = {}; P2 = {}; H = {}; {g}; {da}",
                txt("p1"),
                txt("p2"),
                txt("h")
            ),
            l.density,
            5,
            ud,
        ));
    }
    let mut data = format!("P1 = {}", txt("p1"));
    if let Some(v) = x.vapor {
        data += &format!(
            "; P3 = {}; Ht = {}; DV = {}",
            txt("p3"),
            txt("ht"),
            n(lang, v.dv.unwrap_or(x.air).to_string())
        );
    }
    let mut heights = String::new();
    for (k, v) in [("Hb", txt("hb")), ("Ho", txt("ho"))] {
        if !v.is_empty() {
            heights += &format!("; {k} = {v}");
        }
    }
    out.push(step(
        p(LEVEL),
        &s("A.4"),
        format!("{data}; D = {}{heights}; {g}; {da}", fx(lang, l.density, 4)),
        l.level,
        6,
        ul,
    ));
    if let Some((t, m)) = m {
        out.push(step(
            p(AREA),
            &s("A.5"),
            format!(
                "V = {}; Yb = {}; L = {}{heights}",
                fx(lang, t.volume, 3),
                fx(lang, t.heel, 3),
                fx(lang, l.level, 4)
            ),
            m.area,
            5,
            ua,
        ));
        out.push(step(
            p(HEAD),
            &s("A.6"),
            format!(
                "AE = {}; {data}; L = {}{heights}; {g}; {da}",
                fx(lang, m.area, 4),
                fx(lang, l.level, 4)
            ),
            m.head,
            2,
            um,
        ));
        out.push(step(
            p(HEEL),
            &s("A.7"),
            format!(
                "Yb = {}; VW = {}; D = {}",
                fx(lang, t.heel, 3),
                fx(lang, t.water, 3),
                fx(lang, l.density, 4)
            ),
            m.heel,
            2,
            um,
        ));
        out.push(step(
            p(PRODUCT),
            &s("A.8"),
            format!(
                "Mt = {}; Mb = {}; WR = {}",
                fx(lang, m.head, 1),
                fx(lang, m.heel, 1),
                fx(lang, t.roof, 1)
            ),
            m.mass,
            2,
            um,
        ));
        out.push(step(
            p(IN_AIR),
            &s("A.9"),
            format!("{da}; D = {}", fx(lang, l.density, 4)),
            m.in_air,
            2,
            um,
        ));
    }
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    let s = match f.get("modo") {
        "exactitud" => "Apéndice A, A.10",
        _ if f.get("v").trim().is_empty() => "Apéndice A, A.3 y A.4",
        _ => "Apéndice A, A.3 a A.9",
    };
    format!("API MPMS 16.2 (1994, R2012) {s}")
}

pub static SPEC: Spec = Spec {
    screen: Screen::Htg,
    title: [
        "Masa por presión hidrostática",
        "Mass by hydrostatic pressure",
        "Massa por pressão hidrostática",
    ],
    intro: [
        "Tanque cilíndrico vertical con sensores de presión (HTG): densidad, nivel y masa. No vale para tanques a presión (§1). API retiró esta norma en 2023; sirve para estudio y para sistemas que aún la usan.",
        "Upright cylindrical tank with pressure sensors (HTG): density, level and mass. Not for pressurized tanks (§1). API withdrew this standard in 2023; it is here for study and for systems that still use it.",
        "Tanque cilíndrico vertical com sensores de pressão (HTG): densidade, nível e massa. Não vale para tanques pressurizados (§1). A API retirou esta norma em 2023; serve para estudo e para sistemas que ainda a usam.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "masa"),
        ("up", "kpa"),
        ("dens", "p2"),
        ("techo", "fijo"),
        ("uv", "bbl"),
    ],
    steps,
};

/// Ejemplo D.2 en Pa.
#[cfg(test)]
pub const D2: &str = "?pantalla=masa-presion&up=pa&p1=101537.1275&p2=77029.0725&h=2.5&p3=3500&ht=20&dv=1.25&da=1.2&g=9.815&v=1000";
/// Ejemplo D.2 en pulgadas de agua; V = 1076,391 ft² × 32,8084 ft.
#[cfg(test)]
pub const D2_USC: &str = "?pantalla=masa-presion&up=inh2o&p1=408.3683&p2=309.8003&h=8.2021&p3=14.07646&ht=65.6168&dv=0.078035&da=0.074914&g=32.20144&uv=ft3&v=35314.667";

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

    /// D.2 escrito siguiendo los rótulos de la pantalla.
    #[test]
    fn example_by_labels() {
        let mut f = by_labels(
            &SPEC,
            "masa",
            &[
                ("(P1)", "101,5371275"),
                ("(P2)", "77,0290725"),
                ("(H)", "2,5"),
                ("(P3)", "3,5"),
                ("(Ht)", "20"),
                ("Densidad del vapor", "1,25"),
                ("Densidad del aire", "1,2"),
                ("Gravedad local", "9,815"),
            ],
        );
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].notes.len(), 1);
        assert_eq!(get(&b, "Densidad (kg/m³)"), "1000,0");
        assert_eq!(get(&b, "Nivel (m)"), "10,000");
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 2);
        f.set("v", "1000".into());
        let b = compute(&f, Lang::Es).unwrap();
        assert_eq!(get(&b, "Masa del producto (kg)"), "1000000");
        assert_eq!(get(&b, "Área equivalente (m²)"), "100,000");
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 7);
    }

    #[test]
    fn example_customary() {
        let b = run(D2_USC, Lang::En);
        assert_eq!(get(&b, "Density (lb/ft³)"), "62.428");
        assert_eq!(get(&b, "Level (ft)"), "32.808");
        // Los datos de la norma van redondeados: la masa difiere de 2 204 623 lb en 0,001 %.
        let m: f64 = get(&b, "Product mass (lb)").parse().unwrap();
        assert!((m - 2_204_623.0).abs() < 25.0);
        // En barriles da lo mismo.
        let q = D2_USC
            .replace("uv=ft3", "uv=bbl")
            .replace("v=35314.667", "v=6289.8111");
        let k: f64 = get(&run(&q, Lang::En), "Product mass (lb)")
            .parse()
            .unwrap();
        assert!((m - k).abs() < 2.0);
    }

    #[test]
    fn floating_roof_manual_density_and_accuracy() {
        let q = "?up=kpa&dens=dato&d=850&techo=flotante&p1=80&v=2000&yb=50&vw=10&wr=30000&hb=0.3";
        let b = run(q, Lang::Es);
        assert_eq!(get(&b, "Techo flotante, se resta (kg)"), "30000");
        assert_eq!(get(&b, "Masa por debajo de P1 (Mb) (kg)"), "34000");
        // Sin P3 no pide sus datos.
        let (f, _) = SPEC.parse_query(q);
        assert!(
            !SPEC
                .visible(&f)
                .iter()
                .any(|x| ["p3", "ht", "p2", "uv"].contains(&x.key))
        );
        for (p, e) in [
            ("0.01", "0,10"),
            ("0.02", "0,10"),
            ("0.05", "0,11"),
            ("0.1", "0,14"),
        ] {
            let b = run(&format!("?modo=exactitud&ep={p}&ea=0.1&eg=0"), Lang::Es);
            assert_eq!(get(&b, ACCURACY[0]), e);
        }
    }

    #[test]
    fn messages_name_the_cause() {
        let msg = |q: &str| match compute(&SPEC.parse_query(q).0, Lang::Es) {
            Err(Problem::Bad(m)) => m,
            x => panic!("{x:?}"),
        };
        assert!(msg("?up=kpa&dens=dato&d=0.85&techo=flotante&p1=80").contains("unidad"));
        assert!(msg("?p1=20&p2=0.2&h=5&p3=0.5&ht=20").contains("P2"));
        assert!(
            msg("?dens=dato&d=850&techo=flotante&p1=80&v=2000&yb=50&wr=3000000").contains("techo")
        );
    }

    #[test]
    fn problems() {
        let err = |q: &str| compute(&SPEC.parse_query(q).0, Lang::Es).unwrap_err();
        assert_eq!(err("?p1=100"), Problem::Missing("p2"));
        assert!(matches!(
            err("?p1=100&p2=120&h=2&p3=0&ht=20"),
            Problem::Bad(_)
        ));
        assert!(matches!(
            err(&D2.replace("&v=1000", "&v=1000&vw=5")),
            Problem::Bad(_)
        ));
    }

    const NOISY: &str = "?up=kpa&h=2.5&g=9.80665&da=1.2&p1=9.99&p2=0.002&techo=flotante&hb=0.3&v=280.05&yb=30&wr=1000";

    /// P2 en el vapor con 2 Pa de ruido: sale un número, pero con aviso junto a la masa.
    #[test]
    fn level_at_p2_warns() {
        let b = run(NOISY, Lang::Es);
        assert_eq!(get(&b, "Nivel (m)"), "2,801");
        assert!(b[0].notes[0].contains("sensor P2"));
        // Techo fijo, sin volumen: el aviso va con la densidad.
        let b = run(
            "?up=kpa&h=2.5&g=9.80665&da=1.2&p1=10.504&p2=0.505&p3=0.5&ht=12&dv=1.25",
            Lang::En,
        );
        assert!(b[0].notes[0].contains("sensor P2"));
        // Los ejemplos de la norma no llevan avisos.
        for q in [D2, D2_USC] {
            assert!(run(q, Lang::Es)[0].notes.is_empty());
        }
    }

    /// Un error de unidad da un número absurdo: se avisa con la densidad o con la gravedad.
    #[test]
    fn unit_mistakes_warn() {
        let notes = |q: &str| run(q, Lang::Es)[0].notes.join(" ");
        let q = "?up=kpa&p1=80&p2=60&h=2.5&techo=flotante";
        assert!(!notes(q).contains("ensidad fuera"));
        assert!(notes(&format!("{q}&g=32.17")).contains("9,80665 m/s²"));
        assert!(notes(&format!("{q}&g=9.76")).find("gravedad").is_none());
        assert!(notes(&q.replace("h=2.5", "h=0.25")).contains("470,4 – 1209,5 kg/m³"));
        assert!(notes(&format!("{q}&da=1200")).contains("Densidad fuera"));
        let usc = "?up=psi&p1=14.92&p2=11.41&h=95&techo=flotante";
        assert!(notes(usc).contains("29,4 – 75,5 lb/ft³"));
        // En Pa, tres decimales son miles mal escritos; en kPa son lo normal.
        let p1 = SPEC.fields.iter().find(|x| x.key == "p1").unwrap();
        let (mut f, _) = SPEC.parse_query("?up=pa&p1=101.537");
        assert!(p1.qty_hint(Lang::Es, &f).is_some());
        f.set("up", "kpa".into());
        assert!(p1.qty_hint(Lang::Es, &f).is_none());
    }

    /// Techo flotante sin su masa: el resultado la incluye y se dice.
    #[test]
    fn blank_roof_mass_is_said() {
        let q = "?up=kpa&techo=flotante&p1=95.2&p2=71.9&h=3&da=1.05&g=9.7791&hb=0.35&ho=0.05&v=3541.2&yb=142.6&vw=12.5";
        let b = run(q, Lang::Es);
        assert_eq!(get(&b, "Masa del producto (kg)"), "2806237");
        assert!(b[2].notes[0].starts_with("Sin la masa del techo"));
        let q = format!("{q}&wr=41250");
        let b = run(&q, Lang::Es);
        assert_eq!(get(&b, "Masa del producto (kg)"), "2764987");
        assert_eq!(b[2].notes.len(), 1);
        assert!(b[2].notes[0].contains("patas"));
        // El paso de la masa sobre P1 lleva todos los datos de A.6.
        let st = steps(&SPEC.parse_query(&q).0, Lang::Es).unwrap();
        let head = &st[3];
        assert!(head.section.ends_with("A.6"));
        for k in ["AE =", "P1 =", "L =", "Hb =", "Ho =", "g =", "DA ="] {
            assert!(head.data.contains(k), "{k}");
        }
    }
}
