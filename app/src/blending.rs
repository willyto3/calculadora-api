//! Escenarios 1 a 3 de MPMS 11.3.4 (§6.2 a §6.4) en Agua y etanol: quien mezcla mide volumen,
//! temperatura y presión de cada corriente. Los tres comparten una cuadrícula de datos (etanol,
//! gasolina base y mezcla); lo que cada escenario halla se ve como «se calcula».
//!
//! Los datos viven en `FluidsForm` (los de la mezcla son `t`, `p` y `v`, comunes a la
//! pantalla) y el cálculo, en `api_core::mpms11_3_4`. Todo va a 60 °F y sin redondear (§5.4).

use crate::conv::Row;
use crate::fluids::{self, BlendWarning, FluidsForm, FluidsProblem};
use crate::form::parse_num;
use crate::i18n::{self, Lang, n};
use crate::modules::{T3, pick};
use crate::steps::Step;
use api_core::mpms11_3_4::{
    self as e34, Blending, BlendingError, BlendingSteps, EthanolStream, FlowCondition,
};
use api_core::mpms11_5::round_half_up;
use dioxus::prelude::*;

/// Escenario elegido (1, 2 o 3), si la pantalla está en Mezcla con uno de ellos.
pub fn scenario(f: &FluidsForm) -> Option<u8> {
    match (f.mode.as_str(), f.known.as_str()) {
        ("mezcla", "esc1") => Some(1),
        ("mezcla", "esc2") => Some(2),
        ("mezcla", "esc3") => Some(3),
        _ => None,
    }
}

/// Resultado de la pantalla.
#[derive(Debug, Clone, PartialEq)]
pub struct Mix {
    pub scenario: u8,
    pub r: Blending,
    pub warnings: Vec<BlendWarning>,
}

// ---------- Datos ----------

/// Un dato de la cuadrícula.
struct Cell {
    get: fn(&FluidsForm) -> &String,
    set: fn(&mut FluidsForm, String),
    /// Nombre del dato para el lector de pantalla y los mensajes.
    name: T3,
    /// Escenarios en los que se pide y en los que se puede dejar vacío.
    asked: &'static [u8],
    optional: &'static [u8],
}

const V_E: Cell = Cell {
    get: |f| &f.v_e,
    set: |f, v| f.v_e = v,
    name: ["Volumen de etanol", "Ethanol volume", "Volume de etanol"],
    asked: &[1, 2, 3],
    optional: &[],
};
const V_B: Cell = Cell {
    get: |f| &f.v_b,
    set: |f, v| f.v_b = v,
    name: [
        "Volumen de gasolina base",
        "Gasoline base volume",
        "Volume de gasolina base",
    ],
    asked: &[1],
    optional: &[],
};
const V_M: Cell = Cell {
    get: |f| &f.v,
    set: |f, v| f.v = v,
    name: ["Volumen de la mezcla", "Blend volume", "Volume da mistura"],
    asked: &[1, 2, 3],
    optional: &[1],
};
const T_E: Cell = Cell {
    get: |f| &f.t_e,
    set: |f, v| f.t_e = v,
    name: [
        "Temperatura del etanol",
        "Ethanol temperature",
        "Temperatura do etanol",
    ],
    asked: &[1, 2, 3],
    optional: &[],
};
const T_B: Cell = Cell {
    get: |f| &f.t_b,
    set: |f, v| f.t_b = v,
    name: [
        "Temperatura de la gasolina base",
        "Gasoline base temperature",
        "Temperatura da gasolina base",
    ],
    asked: &[1, 2, 3],
    optional: &[2, 3],
};
const T_M: Cell = Cell {
    get: |f| &f.t,
    set: |f, v| f.t = v,
    name: [
        "Temperatura de la mezcla",
        "Blend temperature",
        "Temperatura da mistura",
    ],
    asked: &[1, 2, 3],
    optional: &[],
};
const P_E: Cell = Cell {
    get: |f| &f.p_e,
    set: |f, v| f.p_e = v,
    name: [
        "Presión del etanol",
        "Ethanol pressure",
        "Pressão do etanol",
    ],
    asked: &[1, 2, 3],
    optional: &[1, 2, 3],
};
const P_B: Cell = Cell {
    get: |f| &f.p_b,
    set: |f, v| f.p_b = v,
    name: [
        "Presión de la gasolina base",
        "Gasoline base pressure",
        "Pressão da gasolina base",
    ],
    asked: &[1, 2, 3],
    optional: &[1, 2, 3],
};
const P_M: Cell = Cell {
    get: |f| &f.p,
    set: |f, v| f.p = v,
    name: [
        "Presión de la mezcla",
        "Blend pressure",
        "Pressão da mistura",
    ],
    asked: &[1, 2, 3],
    optional: &[1, 2, 3],
};
const D_E: Cell = Cell {
    get: |f| &f.rho_e,
    set: |f, v| f.rho_e = v,
    name: [
        "Densidad del etanol a 60 °F",
        "Ethanol density at 60 °F",
        "Densidade do etanol a 60 °F",
    ],
    asked: &[1, 2, 3],
    optional: &[],
};
const D_B: Cell = Cell {
    get: |f| &f.rho_b,
    set: |f, v| f.rho_b = v,
    name: [
        "Densidad de la gasolina base a 60 °F",
        "Gasoline base density at 60 °F",
        "Densidade da gasolina base a 60 °F",
    ],
    asked: &[1, 2],
    optional: &[],
};
const D_M: Cell = Cell {
    get: |f| &f.rho_obs,
    set: |f, v| f.rho_obs = v,
    name: [
        "Densidad de la mezcla a t y P",
        "Blend density at t and P",
        "Densidade da mistura a t e P",
    ],
    asked: &[3],
    optional: &[],
};

const VOLUMES: [Cell; 3] = [V_E, V_B, V_M];
const TEMPS: [Cell; 3] = [T_E, T_B, T_M];
const PRESSURES: [Cell; 3] = [P_E, P_B, P_M];
const DENSITIES: [Cell; 3] = [D_E, D_B, D_M];

/// ¿No se ha escrito ninguno de los datos obligatorios?
pub fn is_empty(f: &FluidsForm, sc: u8) -> bool {
    [VOLUMES, TEMPS, DENSITIES]
        .iter()
        .flatten()
        .filter(|c| c.asked.contains(&sc) && !c.optional.contains(&sc))
        .all(|c| (c.get)(f).trim().is_empty())
}

/// Lee un dato: `None` si no se pide o si es opcional y está vacío.
fn read(f: &FluidsForm, sc: u8, c: &Cell) -> Result<Option<f64>, FluidsProblem> {
    if !c.asked.contains(&sc) {
        return Ok(None);
    }
    let s = (c.get)(f).trim();
    if s.is_empty() {
        return if c.optional.contains(&sc) {
            Ok(None)
        } else {
            Err(FluidsProblem::MissingName(c.name))
        };
    }
    parse_num(s)
        .map(Some)
        .ok_or_else(|| FluidsProblem::NotANumber(s.to_string()))
}

pub fn compute(f: &FluidsForm, sc: u8) -> Result<Mix, FluidsProblem> {
    let all = |cells: [Cell; 3]| -> Result<[Option<f64>; 3], FluidsProblem> {
        Ok([
            read(f, sc, &cells[0])?,
            read(f, sc, &cells[1])?,
            read(f, sc, &cells[2])?,
        ])
    };
    let v = all(VOLUMES)?;
    let t = all(TEMPS)?;
    let p = all(PRESSURES)?;
    let d = all(DENSITIES)?;
    if v.iter().chain(&d).flatten().any(|x| *x <= 0.0) {
        return Err(FluidsProblem::NotPositive);
    }
    if p.iter().flatten().any(|x| *x < 0.0) {
        return Err(FluidsProblem::BadValues);
    }
    // Una presión de la gasolina base sin su temperatura no sirve de nada: se pide.
    if t[1].is_none() && p[1].is_some_and(|x| x > 0.0) {
        return Err(FluidsProblem::MissingName(T_B.name));
    }
    let tu = fluids::temp_unit_from_key(&f.t_unit);
    let pu = fluids::pressure_unit(&f.p_unit);
    let at = |i: usize| {
        t[i].map(|t| FlowCondition {
            t_f: tu.to_f(t),
            p_psig: pu.to_psig(p[i].unwrap_or(0.0)),
        })
    };
    // Los obligatorios ya se revisaron: aquí siempre hay valor.
    let need = |x: Option<f64>| x.ok_or(FluidsProblem::Invalid);
    let (e_at, m_at) = (
        at(0).ok_or(FluidsProblem::Invalid)?,
        at(2).ok_or(FluidsProblem::Invalid)?,
    );
    let ethanol = EthanolStream {
        volume: need(v[0])?,
        at: e_at,
        rho60: need(d[0])?,
    };
    let r = match sc {
        1 => e34::scenario1(
            ethanol,
            need(v[1])?,
            at(1).ok_or(FluidsProblem::Invalid)?,
            need(d[1])?,
            m_at,
            v[2],
        ),
        2 => e34::scenario2(ethanol, need(d[1])?, at(1), need(v[2])?, m_at),
        _ => e34::scenario3(ethanol, at(1), need(v[2])?, need(d[2])?, m_at),
    }
    .map_err(FluidsProblem::Blending)?;
    let mut warnings = Vec::new();
    let conditions = [Some(e_at), at(1), Some(m_at)];
    if r.volume_percent > 95.0
        || !(680.0..=800.0).contains(&r.rho60_bob)
        || conditions
            .iter()
            .flatten()
            .any(|c| !(-40.0..=122.0).contains(&c.t_f) || c.p_psig > 1508.0)
    {
        warnings.push(BlendWarning::OutOfScope);
    }
    Ok(Mix {
        scenario: sc,
        r,
        warnings,
    })
}

// ---------- Textos ----------

const ETHANOL: T3 = ["Etanol", "Ethanol", "Etanol"];
const BASE: T3 = ["Gasolina base", "Gasoline base", "Gasolina base"];
const BLEND: T3 = ["Mezcla", "Blend", "Mistura"];
const VOLUME: T3 = [
    "Volumen (la misma unidad en los tres)",
    "Volume (same unit in all three)",
    "Volume (a mesma unidade nos três)",
];
const TEMPERATURE: T3 = ["Temperatura", "Temperature", "Temperatura"];
const PRESSURE: T3 = [
    "Presión manométrica",
    "Gauge pressure",
    "Pressão manométrica",
];
const DENSITY: T3 = [
    "Densidad a 60 °F (kg/m³)",
    "Density at 60 °F (kg/m³)",
    "Densidade a 60 °F (kg/m³)",
];
const DENSITY_3: T3 = [
    "Densidad (kg/m³): etanol a 60 °F, mezcla a su t y P",
    "Density (kg/m³): ethanol at 60 °F, blend at its t and P",
    "Densidade (kg/m³): etanol a 60 °F, mistura a sua t e P",
];
const FOUND: T3 = ["se calcula", "calculated", "calculado"];
const OPTIONAL: T3 = ["opcional", "optional", "opcional"];

/// Opciones de «Datos que tienes» para los tres escenarios.
pub const OPTIONS: [(&str, T3); 3] = [
    (
        "esc1",
        [
            "Escenario 1: etanol y base medidos",
            "Scenario 1: ethanol and base measured",
            "Cenário 1: etanol e base medidos",
        ],
    ),
    (
        "esc2",
        [
            "Escenario 2: etanol, mezcla y ρ base",
            "Scenario 2: ethanol, blend and base ρ",
            "Cenário 2: etanol, mistura e ρ base",
        ],
    ),
    (
        "esc3",
        [
            "Escenario 3: etanol, mezcla y su ρ",
            "Scenario 3: ethanol, blend and its ρ",
            "Cenário 3: etanol, mistura e sua ρ",
        ],
    ),
];

fn hint(sc: u8) -> T3 {
    match sc {
        1 => [
            "Con el etanol y la gasolina base medidos salen el volumen, la densidad y el % de etanol de la mezcla. Si escribes el volumen medido de la mezcla, se usa ese.",
            "With ethanol and gasoline base measured, you get the blend's volume, density and ethanol %. If you enter the measured blend volume, that one is used.",
            "Com o etanol e a gasolina base medidos saem o volume, a densidade e o % de etanol da mistura. Se você digitar o volume medido da mistura, usa-se esse.",
        ],
        2 => [
            "Con el etanol y la mezcla medidos y la densidad de la gasolina base, sale por iteración cuánta gasolina base entró. Su temperatura y su presión solo hacen falta para el volumen que marcaría su medidor.",
            "With ethanol and blend measured and the gasoline base density, the amount of gasoline base is found by iteration. Its temperature and pressure are only needed for the volume its meter would show.",
            "Com o etanol e a mistura medidos e a densidade da gasolina base, sai por iteração quanta gasolina base entrou. A temperatura e a pressão dela só são necessárias para o volume que o medidor dela marcaria.",
        ],
        _ => [
            "Con el etanol, la mezcla y la densidad de la mezcla a su temperatura y presión, salen por iteración el volumen y la densidad de la gasolina base. La temperatura y la presión de la base solo hacen falta para el volumen que marcaría su medidor.",
            "With the ethanol, the blend and the blend density at its temperature and pressure, the volume and density of the gasoline base are found by iteration. The base's temperature and pressure are only needed for the volume its meter would show.",
            "Com o etanol, a mistura e a densidade da mistura a sua temperatura e pressão, saem por iteração o volume e a densidade da gasolina base. A temperatura e a pressão da base só são necessárias para o volume que o medidor dela marcaria.",
        ],
    }
}

pub fn cite(lang: Lang, sc: u8) -> String {
    let s = pick(lang, &["escenario", "scenario", "cenário"]);
    let and = pick(lang, &["y", "and", "e"]);
    format!(
        "API MPMS 11.3.4-2019 §5 {and} §6.{} ({s} {sc}); MPMS 11.3.3-2019; MPMS 11.1-2004",
        sc + 1
    )
}

/// Mensaje de un caso sin resultado en los escenarios 1 a 3.
pub fn problem_text(lang: Lang, e: &BlendingError) -> String {
    match e {
        BlendingError::Range(e) => i18n::error_text(lang, &crate::form::FormError::Range(e.clone())),
        BlendingError::NoBase => pick(
            lang,
            &[
                "Con estos datos no queda gasolina base: el etanol pesa u ocupa tanto como la mezcla. Revisa los volúmenes y las densidades (§6.4.2 paso 10).",
                "With these data no gasoline base is left: the ethanol weighs or takes up as much as the blend. Check the volumes and densities (§6.4.2 step 10).",
                "Com estes dados não sobra gasolina base: o etanol pesa ou ocupa tanto quanto a mistura. Revise os volumes e as densidades (§6.4.2 passo 10).",
            ],
        )
        .to_string(),
        BlendingError::BaseDensity(rho) => {
            let rho = n(lang, format!("{rho:.1}"));
            match lang {
                Lang::Es => format!("La densidad de la gasolina base sale en {rho} kg/m³ y el escenario 3 solo la acepta de 700 a 800 (§6.4.2 paso 10). Revisa los volúmenes y la densidad de la mezcla; si conoces la de la base, usa el escenario 2."),
                Lang::En => format!("The gasoline base density comes out at {rho} kg/m³ and scenario 3 only accepts 700 to 800 (§6.4.2 step 10). Check the volumes and the blend density; if you know the base's, use scenario 2."),
                Lang::Pt => format!("A densidade da gasolina base sai em {rho} kg/m³ e o cenário 3 só a aceita de 700 a 800 (§6.4.2 passo 10). Revise os volumes e a densidade da mistura; se você conhece a da base, use o cenário 2."),
            }
        }
        BlendingError::NotConverged => pick(
            lang,
            &[
                "La iteración no converge con estos datos: revisa los volúmenes, las temperaturas y las densidades.",
                "The iteration does not converge with these data: check the volumes, temperatures and densities.",
                "A iteração não converge com estes dados: revise os volumes, as temperaturas e as densidades.",
            ],
        )
        .to_string(),
    }
}

// ---------- Cuadrícula ----------

/// Datos de los escenarios 1 a 3: una fila por magnitud y una columna por corriente. La unidad
/// de temperatura y la de presión van junto a su fila.
#[component]
pub fn BlendGrid(fluids: Signal<FluidsForm>, scenario: u8, lang: Lang) -> Element {
    let f = fluids.read().clone();
    let row = |cells: [Cell; 3], unit: &'static str| {
        rsx! {
            for c in cells {
                if c.asked.contains(&scenario) {
                    input {
                        r#type: "text",
                        aria_label: if unit.is_empty() { pick(lang, &c.name).to_string() } else { format!("{} ({unit})", pick(lang, &c.name)) },
                        placeholder: if c.optional.contains(&scenario) && unit != fluids::pressure_label(&f.p_unit) { pick(lang, &OPTIONAL) } else { "" },
                        value: "{(c.get)(&f)}",
                        oninput: move |e| (c.set)(&mut fluids.write(), e.value()),
                    }
                } else {
                    span { class: "found", "{pick(lang, &FOUND)}" }
                }
            }
        }
    };
    let density = if scenario == 3 { DENSITY_3 } else { DENSITY };
    let hints: Vec<String> = [&f.v_e, &f.v_b, &f.v]
        .into_iter()
        .zip(VOLUMES)
        .filter(|(_, c)| c.asked.contains(&scenario))
        .filter_map(|(s, _)| i18n::qty_hint(lang, s))
        .collect();
    rsx! {
        p { class: "hint", "{pick(lang, &hint(scenario))}" }
        div { class: "blend-grid",
            span { class: "blend-col", "{pick(lang, &ETHANOL)}" }
            span { class: "blend-col", "{pick(lang, &BASE)}" }
            span { class: "blend-col", "{pick(lang, &BLEND)}" }
            div { class: "blend-mag", "{pick(lang, &VOLUME)}" }
            {row(VOLUMES, "")}
            div { class: "blend-mag",
                span { "{pick(lang, &TEMPERATURE)}" }
                select {
                    aria_label: "{fluids::texts(lang).t_unit}",
                    value: "{f.t_unit}",
                    onchange: move |e| fluids.write().set_t_unit(e.value()),
                    option { value: "C", selected: f.t_unit == "C", "°C" }
                    option { value: "F", selected: f.t_unit == "F", "°F" }
                }
            }
            {row(TEMPS, fluids::temp_label(&f.t_unit))}
            div { class: "blend-mag",
                span { "{pick(lang, &PRESSURE)}" }
                select {
                    aria_label: "{lang.tr().unit}",
                    value: "{f.p_unit}",
                    onchange: move |e| fluids.write().p_unit = e.value(),
                    for (k , text) in [("kpa", "kPa"), ("psi", "psig"), ("bar", "bar")] {
                        option { value: k, selected: f.p_unit == k, "{text}" }
                    }
                }
            }
            {row(PRESSURES, fluids::pressure_label(&f.p_unit))}
            div { class: "blend-mag", "{pick(lang, &density)}" }
            {row(DENSITIES, "kg/m³")}
        }
        // Una sola nota, aunque varios volúmenes se puedan leer como miles.
        if let Some(h) = hints.first() {
            p { class: "hint", "{h}" }
        }
    }
}

// ---------- Resultado ----------

fn row(lang: Lang, unit: String, x: f64, dec: usize, raw_dec: usize) -> Row {
    let inc = 10f64.powi(-(dec as i32));
    Row {
        unit,
        rounded: n(lang, format!("{:.dec$}", round_half_up(x, inc))),
        raw: n(lang, format!("{x:.raw_dec$}")),
    }
}

/// Las tres tablas del resultado: mezcla, componentes a 60 °F y factores.
pub fn rows(lang: Lang, m: &Mix) -> [(&'static str, Vec<Row>); 3] {
    let c = fluids::texts(lang);
    let r = &m.r;
    let p = |t: T3| pick(lang, &t).to_string();
    let blend = vec![
        row(
            lang,
            p(["Volumen a 60 °F", "Volume at 60 °F", "Volume a 60 °F"]),
            r.v60_bge,
            3,
            6,
        ),
        row(lang, c.volume_percent.to_string(), r.volume_percent, 3, 6),
        row(
            lang,
            p([
                "Densidad a 60 °F (kg/m³)",
                "Density at 60 °F (kg/m³)",
                "Densidade a 60 °F (kg/m³)",
            ]),
            r.rho60_bge,
            3,
            6,
        ),
        row(lang, format!("{} (kg/m³)", c.rho_tp), r.rho_bge, 3, 6),
        row(
            lang,
            p(["Volumen a t y P", "Volume at t and P", "Volume a t e P"]),
            r.v_bge,
            3,
            6,
        ),
    ];
    let mut parts = vec![
        row(
            lang,
            p(["Etanol a 60 °F", "Ethanol at 60 °F", "Etanol a 60 °F"]),
            r.v60_ethanol,
            3,
            6,
        ),
        row(lang, c.rho_bob.to_string(), r.v60_bob, 3, 6),
        row(
            lang,
            p([
                "Densidad de la gasolina base a 60 °F (kg/m³)",
                "Gasoline base density at 60 °F (kg/m³)",
                "Densidade da gasolina base a 60 °F (kg/m³)",
            ]),
            r.rho60_bob,
            3,
            6,
        ),
    ];
    if let Some(v) = r.v_bob {
        parts.push(row(
            lang,
            p([
                "Gasolina base a su t y P",
                "Gasoline base at its t and P",
                "Gasolina base a sua t e P",
            ]),
            v,
            3,
            6,
        ));
    }
    let mut fac = vec![
        row(lang, c.phi.to_string(), r.phi, 4, 6),
        row(lang, c.excess_volume.to_string(), r.excess_volume, 6, 9),
        row(
            lang,
            format!("CTPL {}", pick(lang, &ETHANOL).to_lowercase()),
            r.ctpl_ethanol,
            5,
            7,
        ),
    ];
    if let Some(x) = r.ctpl_bob {
        fac.push(row(
            lang,
            format!("CTPL {}", pick(lang, &BASE).to_lowercase()),
            x,
            5,
            7,
        ));
    }
    fac.extend([
        Row {
            unit: format!("{} (1/°F)", c.alpha_bge),
            rounded: n(lang, format!("{:.9}", r.factors.alpha60_bge)),
            raw: n(lang, format!("{:.9}", r.factors.alpha60_bge)),
        },
        row(
            lang,
            format!("CTPL {}", pick(lang, &BLEND).to_lowercase()),
            r.factors.ctpl,
            5,
            7,
        ),
    ]);
    [
        (pick(lang, &BLEND), blend),
        (
            pick(lang, &["Componentes", "Components", "Componentes"]),
            parts,
        ),
        (c.factors_head, fac),
    ]
}

/// Datos escritos, para el encabezado de los pasos copiados.
pub fn inputs(lang: Lang, f: &FluidsForm, sc: u8) -> Vec<(String, String)> {
    let c = fluids::texts(lang);
    let option = OPTIONS[usize::from(sc) - 1].1;
    let mut v = vec![
        (
            c.mode.to_string(),
            fluids::mode_label(lang, &f.mode).to_string(),
        ),
        (c.known.to_string(), pick(lang, &option).to_string()),
    ];
    let groups = [
        (VOLUMES, ""),
        (TEMPS, fluids::temp_label(&f.t_unit)),
        (PRESSURES, fluids::pressure_label(&f.p_unit)),
        (DENSITIES, "kg/m³"),
    ];
    for (cells, unit) in groups {
        for cell in cells {
            let s = (cell.get)(f).trim();
            if cell.asked.contains(&sc) && !s.is_empty() {
                v.push((
                    pick(lang, &cell.name).to_string(),
                    format!("{} {unit}", n(lang, s)).trim_end().to_string(),
                ));
            }
        }
    }
    v
}

/// Pasos del cálculo: sección y paso de la norma, datos y resultado sin redondear.
pub fn steps(lang: Lang, f: &FluidsForm, m: &Mix) -> Vec<Step> {
    let c = fluids::texts(lang);
    let r = &m.r;
    let sc = m.scenario;
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let sci = |x: f64| n(lang, format!("{x:.2e}"));
    let step_word = pick(lang, &["paso", "step", "passo"]);
    let steps_word = pick(lang, &["pasos", "steps", "passos"]);
    let to = pick(lang, &["a", "to", "a"]);
    let at = |step: u8| format!("MPMS 11.3.4 §6.{}.2 {step_word} {step}", sc + 1);
    let mk =
        |what: String, section: String, data: String, value: f64, digits: usize, unit: &str| Step {
            what,
            section,
            data,
            value,
            digits,
            unit: unit.to_string(),
        };
    let (e, b, g) = (
        pick(lang, &ETHANOL).to_lowercase(),
        pick(lang, &BASE).to_lowercase(),
        pick(lang, &BLEND).to_lowercase(),
    );
    let cond = |t: &str, p: &str| {
        format!(
            "t = {} {}; P = {} {}",
            n(lang, t.trim()),
            fluids::temp_label(&f.t_unit),
            if p.trim().is_empty() {
                "0".to_string()
            } else {
                n(lang, p.trim())
            },
            fluids::pressure_label(&f.p_unit)
        )
    };
    let volume = |s: &str| format!("V = {}", n(lang, s.trim()));
    let v60 = |who: &str| format!("V60 {who}");
    let mut s = vec![
        mk(
            format!("CTPL {e}"),
            format!("{}; MPMS 11.3.3 §4.2", at(1)),
            cond(&f.t_e, &f.p_e),
            r.ctpl_ethanol,
            9,
            "",
        ),
        mk(v60(&e), at(2), volume(&f.v_e), r.v60_ethanol, 6, ""),
    ];
    match &r.steps {
        BlendingSteps::Direct => {
            s.push(mk(
                format!("CTPL {b}"),
                format!("{}; MPMS 11.1 §11.1.6.1", at(3)),
                format!("ρ60 = {}; {}", num(r.rho60_bob, 3), cond(&f.t_b, &f.p_b)),
                r.ctpl_bob.unwrap_or(1.0),
                9,
                "",
            ));
            s.push(mk(v60(&b), at(4), volume(&f.v_b), r.v60_bob, 6, ""));
            s.push(mk(
                c.st_phi.to_string(),
                at(5),
                format!(
                    "V60 {e} = {}; V60 {b} = {}",
                    num(r.v60_ethanol, 6),
                    num(r.v60_bob, 6)
                ),
                r.phi,
                9,
                "",
            ));
        }
        BlendingSteps::Two(v) => {
            for (i, it) in v.iter().enumerate() {
                s.push(mk(
                    format!("{} {}: V60 {b}", c.st_iteration, i + 1),
                    format!("MPMS 11.3.4 §6.3.2 {steps_word} 3 {to} 11"),
                    format!(
                        "V60 {b} = {}; φ = {}; Vε = {}; ρ60 {g} = {}; CTPL {g} = {}; {} = {}",
                        num(it.v60_bob_start, 6),
                        num(it.phi, 6),
                        num(it.excess_volume, 6),
                        num(it.rho60_bge, 3),
                        num(it.ctpl_bge, 6),
                        c.convergence,
                        sci(it.convergence)
                    ),
                    it.v60_bob,
                    6,
                    "",
                ));
            }
        }
        BlendingSteps::Three(v) => {
            for (i, it) in v.iter().enumerate() {
                s.push(mk(
                    format!("{} {}: ρ60 {g}", c.st_iteration, i + 1),
                    format!("MPMS 11.3.4 §6.4.2 {steps_word} 3 {to} 15"),
                    format!(
                        "ρ60 {g} = {}; Vε = {}; V60 {b} = {}; ρ60 {b} = {}; φ = {}; CTPL {g} = {}; {} = {}",
                        num(it.rho60_bge_start, 3),
                        num(it.excess_volume, 6),
                        num(it.v60_bob, 6),
                        num(it.rho60_bob_mass, 3),
                        num(it.phi, 6),
                        num(it.ctpl_bge, 6),
                        c.convergence,
                        sci(it.convergence)
                    ),
                    it.rho60_bge,
                    6,
                    "kg/m³",
                ));
            }
        }
    }
    // Volumen en exceso, α, Fs, CTL y CPL de la mezcla: los mismos pasos del escenario 4.
    s.extend(fluids::factor_steps(
        lang,
        r.phi,
        r.rho60_bob,
        r.excess_volume,
        &r.factors,
    ));
    let (st_ctpl, st_v60, st_pct, st_rho) = match sc {
        1 => (7, 8, 9, 10),
        2 => (8, 9, 6, 7),
        _ => (12, 14, 6, 13),
    };
    s.push(mk(
        format!("CTPL {g}"),
        at(st_ctpl),
        String::new(),
        r.factors.ctpl,
        9,
        "",
    ));
    // En el escenario 1, sin volumen medido de la mezcla, sale de los componentes (Anexo C).
    let from_parts = sc == 1 && f.v.trim().is_empty();
    s.push(mk(
        v60(&g),
        if from_parts {
            format!(
                "MPMS 11.3.4 §5.1.4.5, {} C.3",
                pick(lang, &["Tabla", "Table", "Tabela"])
            )
        } else {
            at(st_v60)
        },
        if from_parts {
            format!(
                "V60 {e} = {}; V60 {b} = {}; Vε = {}",
                num(r.v60_ethanol, 6),
                num(r.v60_bob, 6),
                num(r.excess_volume, 9)
            )
        } else {
            volume(&f.v)
        },
        r.v60_bge,
        6,
        "",
    ));
    s.push(mk(
        c.volume_percent.to_string(),
        at(st_pct),
        format!(
            "V60 {e} = {}; V60 {g} = {}",
            num(r.v60_ethanol, 6),
            num(r.v60_bge, 6)
        ),
        r.volume_percent,
        6,
        "%",
    ));
    s.push(mk(
        format!("ρ60 {g}"),
        at(st_rho),
        if sc == 3 {
            format!("ρ = {}", n(lang, f.rho_obs.trim()))
        } else {
            format!(
                "ρ60 {b} = {}; ρ60 {e} = {}",
                num(r.rho60_bob, 3),
                n(lang, f.rho_e.trim())
            )
        },
        r.rho60_bge,
        6,
        "kg/m³",
    ));
    if sc == 1 {
        s.push(mk(
            c.st_rho_tp.to_string(),
            at(11),
            format!("ρ60 {g} = {}", num(r.rho60_bge, 6)),
            r.rho_bge,
            6,
            "kg/m³",
        ));
    } else if let Some(v) = r.v_bob {
        s.push(mk(
            pick(
                lang,
                &[
                    "Volumen de gasolina base a su t y P",
                    "Gasoline base volume at its t and P",
                    "Volume de gasolina base a sua t e P",
                ],
            )
            .to_string(),
            at(if sc == 2 { 12 } else { 16 }),
            format!("V60 {b} = {}; {}", num(r.v60_bob, 6), cond(&f.t_b, &f.p_b)),
            v,
            6,
            "",
        ));
    }
    s
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::fluids::{FluidsResult, fluids_from_query};

    /// Ejemplo de §6.2 a §6.4 (Tabla 2) en cada escenario: m³, °F, psig y kg/m³.
    pub const SC1: &str = "?pantalla=agua-etanol&modo=mezcla&conocida=esc1&ut=F&up=psi&ve=49.644&te=76&pe=54&de=788&vb=50.603&tb=53&pb=36&db=781&t=57&p=30";
    pub const SC2: &str = "?pantalla=agua-etanol&modo=mezcla&conocida=esc2&ut=F&up=psi&ve=49.644&te=76&pe=54&de=788&db=781&tb=53&pb=36&v=99.926&t=57&p=30";
    pub const SC3: &str = "?pantalla=agua-etanol&modo=mezcla&conocida=esc3&ut=F&up=psi&ve=49.644&te=76&pe=54&de=788&tb=53&pb=36&v=99.926&t=57&p=30&dobs=785.023289";

    fn run(q: &str) -> (FluidsForm, Mix) {
        let (f, problems) = fluids_from_query(q);
        assert!(problems.is_empty(), "{problems:?}");
        match f.compute() {
            Ok(FluidsResult::Mix(m)) => (f, m),
            other => panic!("{q}: {other:?}"),
        }
    }

    fn rounded(lang: Lang, m: &Mix, name: &str) -> String {
        rows(lang, m)
            .iter()
            .flat_map(|(_, r)| r)
            .find(|r| r.unit == name)
            .unwrap_or_else(|| panic!("sin {name}"))
            .rounded
            .clone()
    }

    /// Tablas 3, 4 y 6: los tres escenarios dan las mismas salidas, con las cifras impresas.
    #[test]
    fn norm_example_in_the_three_scenarios() {
        for q in [SC1, SC2, SC3] {
            let (f, m) = run(q);
            for (name, want) in [
                ("Volumen a 60 °F", "100,137"),
                ("Etanol en la mezcla (% vol.)", "49,116"),
                ("Densidad a 60 °F (kg/m³)", "783,368"),
                ("Densidad a t y P (kg/m³)", "785,023"),
                ("Volumen a t y P", "99,926"),
                ("Etanol a 60 °F", "49,183"),
                ("Gasolina base a 60 °F", "50,817"),
                ("Densidad de la gasolina base a 60 °F (kg/m³)", "781,000"),
                ("Gasolina base a su t y P", "50,603"),
                ("Fracción ideal de etanol", "0,4918"),
                ("Volumen en exceso", "0,001372"),
                ("CTPL etanol", "0,99071"),
                ("CTPL gasolina base", "1,00423"),
                ("CTPL mezcla", "1,00211"),
            ] {
                assert_eq!(rounded(Lang::Es, &m, name), want, "{name} en {q}");
            }
            assert!(m.warnings.is_empty());
            // El enlace vuelve a dar los mismos datos y «Limpiar» deja el escenario.
            assert_eq!(fluids_from_query(&f.to_query()).0, f);
            let c = f.cleared();
            assert!(c.is_empty() && scenario(&c) == scenario(&f));
            assert!(matches!(c.compute(), Err(FluidsProblem::MissingName(_))));
        }
    }

    /// Escenario 1 con el volumen medido de la mezcla (§6.2.2 pasos 8 y 9).
    #[test]
    fn scenario_1_uses_the_measured_blend_volume() {
        let (f, m) = run(&format!("{SC1}&v=99.926"));
        assert_eq!(rounded(Lang::Es, &m, "Volumen a 60 °F"), "100,137");
        assert_eq!(
            rounded(Lang::Es, &m, "Etanol en la mezcla (% vol.)"),
            "49,116"
        );
        let s = steps(Lang::Es, &f, &m);
        assert!(s.iter().any(|x| x.section.ends_with("§6.2.2 paso 8")));
        let (f, m) = run(SC1);
        let s = steps(Lang::Es, &f, &m);
        assert!(s.iter().any(|x| x.section.contains("Tabla C.3")));
    }

    /// Los mismos datos en °C y kPa dan lo mismo.
    #[test]
    fn metric_units_give_the_same_result() {
        let c = |f: f64| (f - 32.0) / 1.8;
        let k = |p: f64| api_core::mpms11_1::psi_to_kpa(p);
        let q = format!(
            "?modo=mezcla&conocida=esc2&ut=C&up=kpa&ve=49.644&te={:.9}&pe={:.9}&de=788&db=781&v=99.926&t={:.9}&p={:.9}",
            c(76.0),
            k(54.0),
            c(57.0),
            k(30.0)
        );
        let (_, m) = run(&q);
        assert_eq!(rounded(Lang::Es, &m, "Gasolina base a 60 °F"), "50,817");
        // Sin temperatura de la gasolina base no hay volumen a su t y P.
        assert_eq!(m.r.v_bob, None);
    }

    #[test]
    fn steps_follow_the_printed_iterations() {
        let (f, m) = run(SC2);
        let s = steps(Lang::Es, &f, &m);
        let it: Vec<_> = s
            .iter()
            .filter(|x| x.what.starts_with("Iteración"))
            .collect();
        // Tabla 5: tres vueltas; 50,816 y 50,817 m³.
        assert_eq!(it.len(), 3);
        assert_eq!(it[0].section, "MPMS 11.3.4 §6.3.2 pasos 3 a 11");
        assert!((it[0].value - 50.816).abs() < 5e-4 && (it[2].value - 50.817).abs() < 5e-4);
        let (f, m) = run(SC3);
        let s = steps(Lang::En, &f, &m);
        let it: Vec<_> = s
            .iter()
            .filter(|x| x.what.starts_with("Iteration"))
            .collect();
        // Tabla 7: tres vueltas; 783,372 y 783,368 kg/m³.
        assert_eq!(it.len(), 3);
        assert_eq!(it[0].section, "MPMS 11.3.4 §6.4.2 steps 3 to 15");
        assert!((it[2].value - 783.368).abs() < 5e-4);
        // Ni español en los pasos en inglés ni ecuaciones de la norma.
        for x in &s {
            for w in ["paso", " y ", "Ec.", "mezcla", "gasolina"] {
                assert!(
                    !format!("{} {} {}", x.what, x.section, x.data).contains(w),
                    "{x:?}"
                );
            }
        }
        assert_eq!(inputs(Lang::Es, &f, 3).len(), 12);
    }

    #[test]
    fn problems_name_the_data() {
        let get = |q: &str| fluids_from_query(q).0.compute();
        assert_eq!(
            get(&SC1.replace("&vb=50.603", "")),
            Err(FluidsProblem::MissingName(V_B.name))
        );
        assert_eq!(
            get(&SC2.replace("&tb=53", "")),
            Err(FluidsProblem::MissingName(T_B.name))
        );
        assert_eq!(
            get(&SC3.replace("ve=49.644", "ve=0")),
            Err(FluidsProblem::NotPositive)
        );
        assert_eq!(
            get(&SC3.replace("pe=54", "pe=-1")),
            Err(FluidsProblem::BadValues)
        );
        assert_eq!(
            get(&SC3.replace("ve=49.644", "ve=120")),
            Err(FluidsProblem::Blending(BlendingError::NoBase))
        );
        // Mezcla más liviana: la gasolina base saldría por debajo de 700 kg/m³.
        let Err(FluidsProblem::Blending(e)) = get(&SC3.replace("785.023289", "740")) else {
            panic!("con resultado")
        };
        assert!(problem_text(Lang::Es, &e).contains("de 700 a 800"), "{e:?}");
        let Err(FluidsProblem::Blending(e)) = get(&SC2.replace("&t=57", "&t=400")) else {
            panic!("con resultado")
        };
        assert!(problem_text(Lang::Es, &e).contains("302"), "{e:?}");
    }
}
