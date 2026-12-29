//! Pantalla Placa de orificio (API MPMS 14.3, AGA 3): caudal de gas natural o de un líquido por
//! una placa concéntrica con tomas en las bridas, y la incertidumbre de ese caudal.

use crate::conv::Row;
use crate::form::Screen;
use crate::i18n::{Lang, n};
use crate::modules::{
    Block, Field, ModForm, Problem, Spec, T3, block, fx, need, need_nonneg, need_pos, num, opt_pos,
    pick, row, step, with_cite,
};
use crate::steps::Step;
use api_core::mpms11_5::round_half_up as r;
use api_core::mpms14_3 as c;
use api_core::norm::Norm;

const FLOW: &[&str] = &["caudal"];
const UNC: &[&str] = &["incertidumbre"];
/// Gas con su densidad relativa.
const GR: &[&str] = &["gr"];
/// Fluidos con la densidad escrita.
const RHO: &[&str] = &["gas", "liq"];

const MATERIALS: &[(&str, T3)] = &[
    ("304", ["Inox. 304", "304 stainless", "Inox 304"]),
    ("316", ["Inox. 316", "316 stainless", "Inox 316"]),
    ("monel", ["Monel", "Monel", "Monel"]),
    (
        "carbono",
        ["Acero al carbono", "Carbon steel", "Aço-carbono"],
    ),
];

static FIELDS: [Field; 34] = [
    Field::choice(
        "modo",
        ["Qué se calcula", "What is calculated", "O que se calcula"],
        &[
            ("caudal", ["Caudal", "Flow rate", "Vazão"]),
            (
                "incertidumbre",
                [
                    "Incertidumbre del caudal",
                    "Uncertainty of the flow rate",
                    "Incerteza da vazão",
                ],
            ),
        ],
        &[],
    ),
    Field::choice(
        "u",
        ["Unidades", "Units", "Unidades"],
        &[
            (
                "usc",
                [
                    "in, psia, °F",
                    "in, psia, °F",
                    "in, psia, °F",
                ],
            ),
            ("si", ["mm, kPa, °C", "mm, kPa, °C", "mm, kPa, °C"]),
        ],
        &[],
    )
    .narrow(),
    Field::choice(
        "fluido",
        ["Fluido", "Fluid", "Fluido"],
        &[
            (
                "gr",
                [
                    "Gas, por su Gr",
                    "Gas, by its Gr",
                    "Gás, por sua Gr",
                ],
            ),
            (
                "gas",
                [
                    "Gas, por su ρ",
                    "Gas, by its ρ",
                    "Gás, por sua ρ",
                ],
            ),
            ("liq", ["Líquido", "Liquid", "Líquido"]),
        ],
        FLOW,
    )
    .narrow(),
    Field::num(
        "d",
        [
            "Orificio, d (in o mm)",
            "Orifice bore, d (in or mm)",
            "Orifício, d (in ou mm)",
        ],
        FLOW,
    ),
    Field::num(
        "dt",
        [
            "Tubo por dentro, D (in o mm)",
            "Tube inside, D (in or mm)",
            "Tubo por dentro, D (in ou mm)",
        ],
        FLOW,
    ),
    Field::choice(
        "mp",
        ["Material de la placa", "Plate material", "Material da placa"],
        MATERIALS,
        FLOW,
    )
    .narrow(),
    Field::choice(
        "mt",
        ["Material del tubo", "Tube material", "Material do tubo"],
        MATERIALS,
        FLOW,
    )
    .narrow()
    .hint([
        "Los diámetros, a 68 °F (20 °C), como los da el certificado: se llevan a la temperatura de flujo.",
        "Diameters at 68 °F (20 °C), as the certificate gives them: they are taken to the flowing temperature.",
        "Os diâmetros, a 68 °F (20 °C), como no certificado: são levados à temperatura de escoamento.",
    ]),
    Field::num(
        "dp",
        [
            "Presión diferencial (in H₂O o kPa)",
            "Differential pressure (in H₂O or kPa)",
            "Pressão diferencial (in H₂O ou kPa)",
        ],
        FLOW,
    ),
    Field::num(
        "p",
        [
            "Presión estática absoluta (psia o kPa)",
            "Absolute static pressure (psia or kPa)",
            "Pressão estática absoluta (psia ou kPa)",
        ],
        FLOW,
    ),
    Field::choice(
        "toma",
        [
            "La presión estática se mide",
            "Static pressure is taken",
            "A pressão estática é medida",
        ],
        &[
            ("arriba", ["Aguas arriba", "Upstream", "A montante"]),
            ("abajo", ["Aguas abajo", "Downstream", "A jusante"]),
        ],
        FLOW,
    )
    .narrow(),
    Field::num(
        "t",
        [
            "Temperatura de flujo (°F o °C)",
            "Flowing temperature (°F or °C)",
            "Temperatura de escoamento (°F ou °C)",
        ],
        FLOW,
    )
    .signed(),
    // Gas con su densidad relativa.
    Field::num(
        "gr",
        [
            "Densidad relativa real (Gr)",
            "Real relative density (Gr)",
            "Densidade relativa real (Gr)",
        ],
        FLOW,
    )
    .when("fluido", GR)
    .wide(),
    Field::num(
        "zs",
        [
            "Z a 14,73 psia y 60 °F (Zs)",
            "Z at 14.73 psia and 60 °F (Zs)",
            "Z a 14,73 psia e 60 °F (Zs)",
        ],
        FLOW,
    )
    .when("fluido", GR),
    Field::num(
        "zf",
        [
            "Z a las condiciones de flujo (Zf)",
            "Z at flowing conditions (Zf)",
            "Z nas condições de escoamento (Zf)",
        ],
        FLOW,
    )
    .when("fluido", GR)
    .hint([
        "Las compresibilidades salen de MPMS 14.2 (AGA 8): aquí se escriben, no se calculan.",
        "The compressibilities come from MPMS 14.2 (AGA 8): here they are typed, not calculated.",
        "As compressibilidades saem de MPMS 14.2 (AGA 8): aqui são digitadas, não calculadas.",
    ]),
    // Densidad escrita.
    Field::num(
        "rho",
        [
            "Densidad al fluir (lb/ft³ o kg/m³)",
            "Flowing density (lb/ft³ or kg/m³)",
            "Densidade ao escoar (lb/ft³ ou kg/m³)",
        ],
        FLOW,
    )
    .when("fluido", RHO),
    Field::opt(
        "rhob",
        [
            "Densidad a la base (opcional)",
            "Density at base (optional)",
            "Densidade na base (opcional)",
        ],
        FLOW,
    )
    .when("fluido", RHO),
    Field::opt(
        "mu",
        ["Viscosidad (cP)", "Viscosity (cP)", "Viscosidade (cP)"],
        FLOW,
    ),
    Field::opt(
        "k",
        [
            "Exponente isentrópico (k)",
            "Isentropic exponent (k)",
            "Expoente isentrópico (k)",
        ],
        FLOW,
    )
    .when("fluido", &["gr", "gas"])
    .hint([
        "Vacíos en un gas: 0,010268 cP y 1,3, los que da la norma para gas natural.",
        "Left blank for a gas: 0.010268 cP and 1.3, the ones the standard gives for natural gas.",
        "Vazios em um gás: 0,010268 cP e 1,3, os que a norma dá para gás natural.",
    ]),
    Field::opt(
        "pb",
        [
            "Presión base del contrato (psia o kPa)",
            "Contract base pressure (psia or kPa)",
            "Pressão base do contrato (psia ou kPa)",
        ],
        FLOW,
    )
    .when("fluido", GR),
    Field::opt(
        "tb",
        [
            "Temperatura base del contrato (°F o °C)",
            "Contract base temperature (°F or °C)",
            "Temperatura base do contrato (°F ou °C)",
        ],
        FLOW,
    )
    .signed()
    .when("fluido", GR),
    Field::opt(
        "zb",
        [
            "Z a la base del contrato (Zb)",
            "Z at the contract base (Zb)",
            "Z na base do contrato (Zb)",
        ],
        FLOW,
    )
    .when("fluido", GR)
    .wide()
    .hint([
        "Las tres son opcionales: sin ellas, el volumen sale a 14,73 psia y 60 °F.",
        "All three are optional: without them the volume is given at 14.73 psia and 60 °F.",
        "As três são opcionais: sem elas, o volume sai a 14,73 psia e 60 °F.",
    ]),
    // Incertidumbre.
    Field::choice(
        "ufl",
        ["Fluido", "Fluid", "Fluido"],
        &[
            ("gas", ["Gas", "Gas", "Gás"]),
            ("liq", ["Líquido", "Liquid", "Líquido"]),
        ],
        UNC,
    )
    .narrow(),
    Field::num(
        "beta",
        [
            "Relación de diámetros (β)",
            "Diameter ratio (β)",
            "Relação de diâmetros (β)",
        ],
        UNC,
    ),
    Field::opt(
        "re",
        [
            "Número de Reynolds (opcional)",
            "Reynolds number (optional)",
            "Número de Reynolds (opcional)",
        ],
        UNC,
    )
    .qty(),
    Field::num(
        "udp",
        [
            "Presión diferencial (in H₂O o kPa)",
            "Differential pressure (in H₂O or kPa)",
            "Pressão diferencial (in H₂O ou kPa)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
    Field::num(
        "up",
        [
            "Presión estática absoluta (psia o kPa)",
            "Absolute static pressure (psia or kPa)",
            "Pressão estática absoluta (psia ou kPa)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
    Field::num(
        "ed",
        ["± del orificio, d (%)", "± of the bore, d (%)", "± do orifício, d (%)"],
        UNC,
    ),
    Field::num(
        "edt",
        ["± del tubo, D (%)", "± of the tube, D (%)", "± do tubo, D (%)"],
        UNC,
    ),
    Field::num(
        "edp",
        [
            "± de la presión diferencial (%)",
            "± of the differential pressure (%)",
            "± da pressão diferencial (%)",
        ],
        UNC,
    ),
    Field::num(
        "erho",
        ["± de la densidad (%)", "± of the density (%)", "± da densidade (%)"],
        UNC,
    )
    .when("ufl", &["liq"]),
    Field::num(
        "ep",
        [
            "± de la presión estática (%)",
            "± of the static pressure (%)",
            "± da pressão estática (%)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
    Field::num(
        "ez",
        [
            "± de la compresibilidad (%)",
            "± of the compressibility (%)",
            "± da compressibilidade (%)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
    Field::num(
        "et",
        [
            "± de la temperatura absoluta (%)",
            "± of the absolute temperature (%)",
            "± da temperatura absoluta (%)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
    Field::num(
        "eg",
        [
            "± de la densidad relativa (%)",
            "± of the relative density (%)",
            "± da densidade relativa (%)",
        ],
        UNC,
    )
    .when("ufl", &["gas"]),
];

fn bad(lang: Lang, t: T3) -> Problem {
    Problem::Bad(pick(lang, &t).to_string())
}

fn units(f: &ModForm) -> c::Units {
    if f.get("u") == "si" {
        c::Units::Si
    } else {
        c::Units::Usc
    }
}

/// Factores de lo que se escribe a lo que usa el núcleo: longitud, presión (diferencial y
/// estática) y viscosidad.
fn to_core(u: c::Units) -> (f64, f64, f64) {
    match u {
        c::Units::Usc => (1.0, 1.0, 1.0),
        c::Units::Si => (1e-3, 1e3, 1e-3),
    }
}

/// Masa, volumen, densidad y presión en pantalla, y segundos del caudal del núcleo a la hora.
fn names(u: c::Units) -> ([&'static str; 4], f64) {
    match u {
        c::Units::Usc => (["lb/h", "ft³/h", "lb/ft³", "psia"], 1.0),
        c::Units::Si => (["kg/h", "m³/h", "kg/m³", "kPa"], 3600.0),
    }
}

fn material(k: &str) -> c::Material {
    match k {
        "304" => c::Material::Ss304,
        "monel" => c::Material::Monel,
        "carbono" => c::Material::CarbonSteel,
        _ => c::Material::Ss316,
    }
}

fn problem(lang: Lang, e: c::Problem) -> Problem {
    let (section, text): (&str, T3) = match e {
        c::Problem::Data => (
            "§5.2",
            [
                "Revisa los datos: todos deben ser mayores que cero y la temperatura, mayor que el cero absoluto.",
                "Check the data: every value must be greater than zero and the temperature above absolute zero.",
                "Confira os dados: todos devem ser maiores que zero e a temperatura, acima do zero absoluto.",
            ],
        ),
        c::Problem::Bore => (
            "§5.2.2.3",
            [
                "El orificio debe ser menor que el tubo: revisa d y D.",
                "The bore must be smaller than the tube: check d and D.",
                "O orifício deve ser menor que o tubo: confira d e D.",
            ],
        ),
        c::Problem::Expansion => (
            "§5.2.2.7",
            [
                "La presión diferencial es muy alta para esa presión estática: revisa las unidades y que la estática sea absoluta.",
                "The differential pressure is too high for that static pressure: check the units and that the static one is absolute.",
                "A pressão diferencial é alta demais para essa pressão estática: confira as unidades e se a estática é absoluta.",
            ],
        ),
    };
    Problem::Bad(with_cite(
        lang,
        Norm::Mpms14_3.at(section),
        pick(lang, &text),
    ))
}

/// Condiciones base del contrato: presión, temperatura y Z, en las unidades del núcleo.
type Base = (f64, f64, f64);

struct Case {
    meter: c::Meter,
    density: c::Density,
    base_density: Option<f64>,
    contract: Option<Base>,
    flow: c::Flow,
}

fn contract(f: &ModForm, lang: Lang, kp: f64) -> Result<Option<Base>, Problem> {
    let base = (opt_pos(f, "pb")?, num(f, "tb", false)?, opt_pos(f, "zb")?);
    match base {
        (None, None, None) => Ok(None),
        (Some(p), Some(t), Some(z)) => Ok(Some((p * kp, t, z))),
        _ => Err(bad(
            lang,
            [
                "Para la base del contrato hacen falta los tres datos: presión, temperatura y Zb.",
                "The contract base needs all three values: pressure, temperature and Zb.",
                "A base do contrato precisa dos três dados: pressão, temperatura e Zb.",
            ],
        )),
    }
}

fn case(f: &ModForm, lang: Lang) -> Result<Case, Problem> {
    let u = units(f);
    let (kl, kp, kv) = to_core(u);
    let liquid = f.get("fluido") == "liq";
    let relative = f.get("fluido") == "gr";
    let p = need_pos(f, "p")? * kp;
    let mu = match opt_pos(f, "mu")? {
        Some(x) => x,
        None if liquid => return Err(Problem::Missing("mu")),
        None => c::GAS_VISCOSITY,
    };
    let meter = c::Meter {
        units: u,
        bore: need_pos(f, "d")? * kl,
        tube: need_pos(f, "dt")? * kl,
        plate_material: material(f.get("mp")),
        tube_material: material(f.get("mt")),
        dp: need_pos(f, "dp")? * kp,
        pressure: if f.get("toma") == "abajo" {
            c::Pressure::Downstream(p)
        } else {
            c::Pressure::Upstream(p)
        },
        t: need(f, "t")?,
        viscosity: mu * kv,
        k: if liquid {
            None
        } else {
            Some(opt_pos(f, "k")?.unwrap_or(c::GAS_K))
        },
    };
    let (density, base_density, base) = if relative {
        let g = c::Gas {
            gr: need_pos(f, "gr")?,
            zs: need_pos(f, "zs")?,
            zf: need_pos(f, "zf")?,
        };
        (
            c::Density::RealGas(g),
            Some(g.reference_density(u)),
            contract(f, lang, kp)?,
        )
    } else {
        (
            c::Density::Known(need_pos(f, "rho")?),
            opt_pos(f, "rhob")?,
            None,
        )
    };
    let flow = c::flow(&meter, density).map_err(|e| problem(lang, e))?;
    Ok(Case {
        meter,
        density,
        base_density,
        contract: base,
        flow,
    })
}

impl Case {
    /// Volumen por hora a la base: 14,73 psia y 60 °F, o la de la densidad escrita.
    fn at_base(&self) -> Option<f64> {
        let (_, h) = names(self.meter.units);
        self.base_density.map(|d| self.flow.at_base(d) * h)
    }

    /// Volumen por hora a la base del contrato.
    fn at_contract(&self) -> Option<f64> {
        let (pb, tb, zb) = self.contract?;
        let c::Density::RealGas(g) = self.density else {
            return None;
        };
        Some(c::to_base(
            self.meter.units,
            self.at_base()?,
            pb,
            tb,
            zb,
            g.zs,
        ))
    }
}

/// Renglón con seis cifras significativas, las que imprimen los ejemplos de 14.3.4 §5.3.7.
fn six(lang: Lang, label: &str, x: f64) -> Row {
    let e = 5 - x.abs().log10().floor() as i32;
    let rounded = r(x, 10f64.powi(-e));
    let d = e.clamp(0, 12) as usize;
    row(lang, label, rounded, d, x, d + 3)
}

const MASS: T3 = ["Masa", "Mass", "Massa"];
const FLOWING: T3 = [
    "Volumen a condiciones de flujo",
    "Volume at flowing conditions",
    "Volume nas condições de escoamento",
];
const BASE: T3 = [
    "Volumen a la base",
    "Volume at base conditions",
    "Volume na base",
];
const CONTRACT: T3 = [
    "Volumen a la base del contrato",
    "Volume at the contract base",
    "Volume na base do contrato",
];
const CD: T3 = [
    "Coeficiente de descarga (Cd)",
    "Discharge coefficient (Cd)",
    "Coeficiente de descarga (Cd)",
];
const EXPANSION: T3 = [
    "Factor de expansión (Y1)",
    "Expansion factor (Y1)",
    "Fator de expansão (Y1)",
];
const DENSITY: T3 = [
    "Densidad al fluir",
    "Flowing density",
    "Densidade ao escoar",
];

/// Volumen a 14,73 psia y 60 °F, con la unidad de cada sistema.
fn reference_name(lang: Lang, u: c::Units) -> String {
    let text = match (u, lang) {
        (c::Units::Usc, Lang::Es) => "Volumen a 14,73 psia y 60 °F",
        (c::Units::Usc, Lang::En) => "Volume at 14.73 psia and 60 °F",
        (c::Units::Usc, Lang::Pt) => "Volume a 14,73 psia e 60 °F",
        (c::Units::Si, Lang::Es) => "Volumen a 101,56 kPa y 15,56 °C",
        (c::Units::Si, Lang::En) => "Volume at 101.56 kPa and 15.56 °C",
        (c::Units::Si, Lang::Pt) => "Volume a 101,56 kPa e 15,56 °C",
    };
    text.to_string()
}

fn base_name(lang: Lang, x: &Case) -> String {
    match x.density {
        c::Density::RealGas(_) => reference_name(lang, x.meter.units),
        c::Density::Known(_) => pick(lang, &BASE).to_string(),
    }
}

fn compute(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    if f.get("modo") == "incertidumbre" {
        return compute_uncertainty(f, lang);
    }
    let p = |t: T3| pick(lang, &t);
    let x = case(f, lang)?;
    let ([um, uv, ud, _], h) = names(x.meter.units);
    let mut rows = Vec::new();
    if let Some(v) = x.at_contract() {
        rows.push(six(lang, &format!("{} ({uv})", p(CONTRACT)), v));
    }
    if let Some(v) = x.at_base() {
        rows.push(six(lang, &format!("{} ({uv})", base_name(lang, &x)), v));
    }
    rows.push(six(lang, &format!("{} ({um})", p(MASS)), x.flow.mass * h));
    rows.push(six(
        lang,
        &format!("{} ({uv})", p(FLOWING)),
        x.flow.volume * h,
    ));
    let bore_min = match x.meter.units {
        c::Units::Usc => c::BORE_MIN_IN,
        c::Units::Si => c::BORE_MIN_IN * 0.0254,
    };
    let w = &x.flow;
    let out = block(lang, &["Caudal", "Flow rate", "Vazão"], rows)
        .with_note_if(
            w.reynolds < c::RE_MIN,
            p([
                "El Reynolds queda por debajo de 4000: el coeficiente de descarga ya no tiene la incertidumbre que da la norma.",
                "The Reynolds number is below 4000: the discharge coefficient no longer has the uncertainty the standard states.",
                "O Reynolds fica abaixo de 4000: o coeficiente de descarga já não tem a incerteza que a norma dá.",
            ]),
        )
        .with_note_if(
            w.beta < c::BETA_RANGE.0 || w.beta > c::BETA_RANGE.1,
            p([
                "β queda fuera de 0,1 a 0,75, el intervalo que cubre la norma.",
                "β is outside 0.1 to 0.75, the range the standard covers.",
                "β fica fora de 0,1 a 0,75, o intervalo que a norma cobre.",
            ]),
        )
        .with_note_if(
            x.meter.bore <= bore_min,
            p([
                "La norma cubre orificios de más de 0,45 in (11,4 mm).",
                "The standard covers bores larger than 0.45 in (11.4 mm).",
                "A norma cobre orifícios de mais de 0,45 in (11,4 mm).",
            ]),
        );
    let mut rows = vec![
        row(lang, "β", r(w.beta, 1e-6), 6, w.beta, 9),
        row(lang, p(CD), r(w.cd, 1e-6), 6, w.cd, 9),
        row(
            lang,
            p([
                "Número de Reynolds",
                "Reynolds number",
                "Número de Reynolds",
            ]),
            r(w.reynolds, 1.0),
            0,
            w.reynolds,
            2,
        ),
    ];
    if x.meter.k.is_some() {
        rows.push(row(lang, p(EXPANSION), r(w.y1, 1e-6), 6, w.y1, 9));
    }
    if let c::Density::RealGas(_) = x.density {
        rows.push(six(lang, &format!("{} ({ud})", p(DENSITY)), w.density));
    }
    Ok(vec![
        out,
        block(
            lang,
            &["De dónde sale", "Where it comes from", "De onde sai"],
            rows,
        ),
    ])
}

/// Relación de presiones y resultado de la incertidumbre.
fn unc(f: &ModForm, lang: Lang) -> Result<(Option<f64>, c::FlowUncertainty), Problem> {
    let gas = f.get("ufl") != "liq";
    let beta = need_pos(f, "beta")?;
    if beta >= 1.0 {
        return Err(problem(lang, c::Problem::Bore));
    }
    let re = opt_pos(f, "re")?;
    let x1 = if gas {
        // 27,7072 in H₂O (60 °F) por psi: Tabla 10 de 14.3.4.
        let per = if units(f) == c::Units::Usc {
            27.7072
        } else {
            1.0
        };
        Some(need_pos(f, "udp")? / (per * need_pos(f, "up")?))
    } else {
        None
    };
    let u = c::Uncertainties {
        bore: need_nonneg(f, "ed")?,
        tube: need_nonneg(f, "edt")?,
        dp: need_nonneg(f, "edp")?,
        density: if gas {
            c::DensityUncertainty::Gas {
                pressure: need_nonneg(f, "ep")?,
                z: need_nonneg(f, "ez")?,
                temperature: need_nonneg(f, "et")?,
                relative_density: need_nonneg(f, "eg")?,
            }
        } else {
            c::DensityUncertainty::Direct(need_nonneg(f, "erho")?)
        },
    };
    let x = c::uncertainty(beta, re, x1, &u).map_err(|e| problem(lang, e))?;
    Ok((x1, x))
}

/// Nombre de cada término, en el orden de las tablas de la norma.
fn terms(lang: Lang, x: &c::FlowUncertainty) -> Vec<(&'static str, c::Term)> {
    let p = |t: T3| pick(lang, &t);
    let mut out = vec![(p(CD), x.cd)];
    if let Some(y) = x.y {
        out.push((p(EXPANSION), y));
    }
    out.push((p(["Orificio, d", "Bore, d", "Orifício, d"]), x.bore));
    out.push((p(["Tubo, D", "Tube, D", "Tubo, D"]), x.tube));
    out.push((
        p([
            "Presión diferencial",
            "Differential pressure",
            "Pressão diferencial",
        ]),
        x.dp,
    ));
    let density: &[T3] = if x.density.len() == 1 {
        &[["Densidad", "Density", "Densidade"]]
    } else {
        &[
            ["Presión estática", "Static pressure", "Pressão estática"],
            ["Compresibilidad", "Compressibility", "Compressibilidade"],
            ["Temperatura", "Temperature", "Temperatura"],
            [
                "Densidad relativa",
                "Relative density",
                "Densidade relativa",
            ],
        ]
    };
    out.extend(density.iter().map(|t| p(*t)).zip(x.density.iter().copied()));
    out
}

const TOTAL: T3 = [
    "± del caudal másico (%)",
    "± of the mass flow (%)",
    "± da vazão mássica (%)",
];
const CD_UNC: T3 = ["± de Cd (%)", "± of Cd (%)", "± de Cd (%)"];

fn compute_uncertainty(f: &ModForm, lang: Lang) -> Result<Vec<Block>, Problem> {
    let p = |t: T3| pick(lang, &t);
    let (_, x) = unc(f, lang)?;
    let two = |t: &str, v: f64| row(lang, t, r(v, 0.01), 2, v, 5);
    let mut rows = vec![two(p(TOTAL), x.total), two(p(CD_UNC), x.cd.u)];
    if let Some(y) = x.y {
        rows.push(two(
            p([
                "± del factor de expansión (%)",
                "± of the expansion factor (%)",
                "± do fator de expansão (%)",
            ]),
            y.u,
        ));
    }
    let beta = need_pos(f, "beta")?;
    let first = block(
        lang,
        &["Incertidumbre (95 %)", "Uncertainty (95 %)", "Incerteza (95 %)"],
        rows,
    )
    .with_note_if(
        opt_pos(f, "re")?.is_some_and(|re| re < c::RE_MIN)
            || beta < c::BETA_RANGE.0
            || beta > c::BETA_RANGE.1,
        p([
            "La norma da estas incertidumbres para β de 0,1 a 0,75 y Reynolds de 4000 o más.",
            "The standard gives these uncertainties for β from 0.1 to 0.75 and Reynolds of 4000 or more.",
            "A norma dá estas incertezas para β de 0,1 a 0,75 e Reynolds de 4000 ou mais.",
        ]),
    );
    let all = x.total * x.total;
    let rows = terms(lang, &x)
        .into_iter()
        .map(|(name, t)| {
            let share = t.square() / all * 100.0;
            row(lang, name, r(share, 0.1), 1, share, 3)
        })
        .collect();
    let mut second = block(
        lang,
        &[
            "Qué pesa más en ese ± (%)",
            "What weighs most in that ± (%)",
            "O que mais pesa nesse ± (%)",
        ],
        rows,
    );
    second.notes.push(
        p([
            "Vale para un medidor instalado y mantenido como pide 14.3.2; la instalación, el desgaste y la suciedad se suman aparte.",
            "It holds for a meter installed and kept as 14.3.2 requires; installation, wear and dirt add to it.",
            "Vale para um medidor instalado e mantido como pede 14.3.2; a instalação, o desgaste e a sujeira somam-se à parte.",
        ])
        .to_string(),
    );
    Ok(vec![first, second])
}

fn steps(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let txt = |k: &str| n(lang, f.get(k).trim());
    if f.get("modo") == "incertidumbre" {
        return steps_uncertainty(f, lang);
    }
    let x = case(f, lang).ok()?;
    let s = |s: &str| format!("MPMS 14.3.4 §{s}");
    let ([um, uv, ud, up], h) = names(x.meter.units);
    let si = x.meter.units == c::Units::Si;
    let ul = if si { "mm" } else { "in" };
    let udp = if si { "kPa" } else { "in H₂O" };
    let ut = if si { "°C" } else { "°F" };
    let (kl, kp, _) = to_core(x.meter.units);
    let w = &x.flow;
    let t = format!("T = {} {ut}", txt("t"));
    let mut out = vec![
        step(
            p([
                "Orificio a la temperatura de flujo",
                "Bore at flowing temperature",
                "Orifício à temperatura de escoamento",
            ]),
            &s("5.2.2.1"),
            format!("d = {} {ul}; {t}", txt("d")),
            w.bore / kl,
            6,
            ul,
        ),
        step(
            p([
                "Tubo a la temperatura de flujo",
                "Tube at flowing temperature",
                "Tubo à temperatura de escoamento",
            ]),
            &s("5.2.2.2"),
            format!("D = {} {ul}; {t}", txt("dt")),
            w.tube / kl,
            6,
            ul,
        ),
        step(
            p([
                "Relación de diámetros (β)",
                "Diameter ratio (β)",
                "Relação de diâmetros (β)",
            ]),
            &s("5.2.2.3"),
            format!(
                "{}; {} {ul}",
                fx(lang, w.bore / kl, 6),
                fx(lang, w.tube / kl, 6)
            ),
            w.beta,
            8,
            "",
        ),
        step(
            p([
                "Factor de velocidad de aproximación (Ev)",
                "Velocity of approach factor (Ev)",
                "Fator de velocidade de aproximação (Ev)",
            ]),
            &s("5.2.2.4"),
            format!("β = {}", fx(lang, w.beta, 6)),
            w.ev,
            8,
            "",
        ),
    ];
    let dp = format!("ΔP = {} {udp}", txt("dp"));
    if f.get("toma") == "abajo" {
        out.push(step(
            p([
                "Presión aguas arriba, desde la de aguas abajo",
                "Upstream pressure, from the downstream one",
                "Pressão a montante, a partir da de jusante",
            ]),
            &s("5.2.2.6"),
            format!("P = {} {up}; {dp}", txt("p")),
            w.p1 / kp,
            5,
            up,
        ));
    }
    if let Some(k) = x.meter.k {
        out.push(step(
            p(EXPANSION),
            &s("5.2.2.7"),
            format!(
                "{dp}; P1 = {} {up}; k = {}; β = {}",
                fx(lang, w.p1 / kp, 3),
                n(lang, k.to_string()),
                fx(lang, w.beta, 6)
            ),
            w.y1,
            8,
            "",
        ));
    }
    if let c::Density::RealGas(g) = x.density {
        out.push(step(
            p([
                "Densidad relativa ideal, desde la real",
                "Ideal relative density, from the real one",
                "Densidade relativa ideal, a partir da real",
            ]),
            &s("5.3.1"),
            format!("Gr = {}; Zs = {}", txt("gr"), txt("zs")),
            g.ideal(),
            8,
            "",
        ));
        out.push(step(
            p(DENSITY),
            &s("5.3.1"),
            format!(
                "Gi = {}; P1 = {} {up}; {t}; Zf = {}",
                fx(lang, g.ideal(), 6),
                fx(lang, w.p1 / kp, 3),
                txt("zf")
            ),
            w.density,
            7,
            ud,
        ));
    }
    let rho = format!("{} {ud}", fx(lang, w.density, 6));
    let mu = x.meter.viscosity / to_core(x.meter.units).2;
    out.push(step(
        &format!(
            "{}, {}",
            p(CD),
            match (lang, w.iterations) {
                (Lang::En, 1) => "1 pass".to_string(),
                (Lang::En, k) => format!("{k} passes"),
                (Lang::Es, 1) => "1 vuelta".to_string(),
                (Lang::Es, k) => format!("{k} vueltas"),
                (Lang::Pt, 1) => "1 volta".to_string(),
                (Lang::Pt, k) => format!("{k} voltas"),
            }
        ),
        &s("5.2.2.10"),
        format!(
            "β; D; {rho}; {} cP; Re = {}",
            n(lang, format!("{}", r(mu, 1e-9))),
            fx(lang, w.reynolds, 0)
        ),
        w.cd,
        8,
        "",
    ));
    out.push(step(
        p(["Caudal másico", "Mass flow", "Vazão mássica"]),
        &s("5.2.2.11"),
        format!(
            "Cd; Ev; {}d; {dp}; {rho}",
            if x.meter.k.is_some() { "Y1; " } else { "" }
        ),
        w.mass * h,
        5,
        um,
    ));
    let mass = format!("{} {um}", fx(lang, w.mass * h, 3));
    out.push(step(
        p(FLOWING),
        &s("5.2.2.12"),
        format!("{mass}; {rho}"),
        w.volume * h,
        5,
        uv,
    ));
    if let (Some(v), Some(d)) = (x.at_base(), x.base_density) {
        out.push(step(
            &base_name(lang, &x),
            &s("5.2.2.13"),
            format!("{mass}; {} {ud}", fx(lang, d, 7)),
            v,
            5,
            uv,
        ));
    }
    if let (Some(v), Some(b)) = (x.at_contract(), x.at_base()) {
        out.push(step(
            p(CONTRACT),
            "MPMS 14.3.3 §4.4",
            format!(
                "{} {uv}; Pb = {} {up}; Tb = {} {ut}; Zb = {}; Zs = {}",
                fx(lang, b, 3),
                txt("pb"),
                txt("tb"),
                txt("zb"),
                txt("zs")
            ),
            v,
            5,
            uv,
        ));
    }
    Some(out)
}

fn steps_uncertainty(f: &ModForm, lang: Lang) -> Option<Vec<Step>> {
    let p = |t: T3| pick(lang, &t);
    let txt = |k: &str| n(lang, f.get(k).trim());
    let (x1, x) = unc(f, lang).ok()?;
    let mut cd = format!("β = {}", txt("beta"));
    if !f.get("re").trim().is_empty() {
        cd += &format!("; Re = {}", txt("re"));
    }
    let mut out = vec![step(p(CD_UNC), "MPMS 14.3.1 §12.4.1", cd, x.cd.u, 5, "%")];
    if let (Some(y), Some(x1)) = (x.y, x1) {
        out.push(step(
            p([
                "Presión diferencial sobre la estática (x1)",
                "Differential over static pressure (x1)",
                "Pressão diferencial sobre a estática (x1)",
            ]),
            "MPMS 14.3.3 §5.6.2",
            format!("{}; {}", txt("udp"), txt("up")),
            x1,
            7,
            "",
        ));
        out.push(step(
            p([
                "± del factor de expansión (%)",
                "± of the expansion factor (%)",
                "± do fator de expansão (%)",
            ]),
            "MPMS 14.3.1 §12.4.2",
            format!("x1 = {}", fx(lang, x1, 6)),
            y.u,
            5,
            "%",
        ));
    }
    let all: Vec<_> = terms(lang, &x)
        .into_iter()
        .map(|(name, t)| format!("{name}: {} %", fx(lang, (t.u * t.s).abs(), 4)))
        .collect();
    out.push(step(
        p([
            "± del caudal, con lo que aporta cada dato",
            "± of the flow rate, with what each value adds",
            "± da vazão, com o que cada dado acrescenta",
        ]),
        "MPMS 14.3.1 §12.3.1",
        all.join("; "),
        x.total,
        5,
        "%",
    ));
    Some(out)
}

fn cite(f: &ModForm, _lang: Lang) -> String {
    if f.get("modo") == "incertidumbre" {
        "API MPMS 14.3.1 (2012, R2017) §12".to_string()
    } else if f.get("fluido") == "gr" {
        "API MPMS 14.3.4 (2019) §5.2 y §5.3; 14.3.3 (2013, R2021) §4 y §6".to_string()
    } else {
        "API MPMS 14.3.4 (2019) §5.2".to_string()
    }
}

pub static SPEC: Spec = Spec {
    screen: Screen::Orifice,
    title: ["Placa de orificio", "Orifice meter", "Placa de orifício"],
    intro: [
        "Caudal de gas natural o de un líquido por una placa concéntrica con tomas en las bridas (AGA 3), y cuánto puede variar.",
        "Flow of natural gas or a liquid through a concentric plate with flange taps (AGA 3), and how much it can vary.",
        "Vazão de gás natural ou de um líquido por uma placa concêntrica com tomadas nos flanges (AGA 3), e quanto pode variar.",
    ],
    fields: &FIELDS,
    compute,
    cite,
    defaults: &[
        ("modo", "caudal"),
        ("u", "usc"),
        ("fluido", "gr"),
        ("mp", "316"),
        ("mt", "carbono"),
        ("toma", "arriba"),
        ("ufl", "gas"),
    ],
    steps,
};

/// 14.3.3 Anexo C: gas de Gr 0,570 con base de contrato de 14,65 psia y 50 °F. La viscosidad de
/// la norma, 0,0000069 lbm/(ft·s), en cP.
#[cfg(test)]
pub const ANEXO_C: &str = "?pantalla=orificio&fluido=gr&d=4&dt=8.071&mp=304&mt=carbono&dp=50&p=370&t=65&gr=0.570&zs=0.997971&zf=0.951308&mu=0.010268331&pb=14.65&tb=50&zb=0.997839";
/// 14.3.4 §5.3.7.2, ejemplo 1: presión aguas abajo, en SI.
#[cfg(test)]
pub const SI_EX1: &str = "?pantalla=orificio&u=si&fluido=gas&d=50.8&dt=102.24&mp=316&mt=carbono&dp=4.98&p=1374&toma=abajo&t=30&rho=9.94929&rhob=0.752756&mu=0.010268&k=1.3";
/// 14.3.4 §5.4.3, caso 22: líquido.
#[cfg(test)]
pub const LIQUID: &str = "?pantalla=orificio&fluido=liq&d=0.875&dt=8.071&mp=316&mt=carbono&dp=100&p=1000&t=75&rho=4.02316&rhob=4.01361&mu=0.106";
/// 14.3.1 §12.5.2, Tabla 7: incertidumbre con gas natural.
#[cfg(test)]
pub const TABLE7: &str = "?pantalla=orificio&modo=incertidumbre&ufl=gas&beta=0.5&udp=50&up=250&ed=0.05&edt=0.25&edp=0.50&ep=0.50&ez=0.1&et=0.25&eg=0.60";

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

    /// Valor sin redondear de un renglón.
    fn raw(b: &[Block], u: &str) -> f64 {
        b.iter()
            .flat_map(|b| &b.rows)
            .find(|r| r.unit == u)
            .unwrap_or_else(|| panic!("{u}"))
            .raw
            .replace(',', ".")
            .parse()
            .unwrap()
    }

    /// La norma acepta 50 ppm contra sus valores (14.3.4 §5.4).
    fn near(x: f64, want: f64) {
        assert!((x / want - 1.0).abs() < 50e-6, "{x} contra {want}");
    }

    fn run(q: &str, lang: Lang) -> Vec<Block> {
        let (f, p) = SPEC.parse_query(q);
        assert!(p.is_empty(), "{p:?}");
        compute(&f, lang).unwrap()
    }

    /// 14.3.4 §5.3.7.1, ejemplo 1, escrito siguiendo los rótulos de la pantalla.
    #[test]
    fn example_by_labels() {
        let g = by_labels(
            &SPEC,
            "caudal",
            &[
                ("Fluido", "gas"),
                ("se mide", "abajo"),
                ("Orificio, d", "2"),
                ("Tubo por dentro", "4,025"),
                ("Presión diferencial", "20"),
                ("estática absoluta", "199,3"),
                ("Temperatura de flujo", "86"),
                ("Densidad al fluir", "0,621170"),
                ("Densidad a la base", "0,0470108"),
            ],
        );
        let b = compute(&g, Lang::Es).unwrap();
        near(raw(&b, "Masa (lb/h)"), 3151.95);
        near(raw(&b, "Volumen a la base (ft³/h)"), 67047.4);
        assert_eq!(get(&b, "Coeficiente de descarga (Cd)"), "0,603763");
        assert!(b[0].notes.is_empty());
        // Con la presión abajo hay un paso más: la de aguas arriba.
        assert_eq!(steps(&g, Lang::Es).unwrap().len(), 10);
    }

    #[test]
    fn gas_by_relative_density() {
        let b = run(ANEXO_C, Lang::Es);
        near(raw(&b, "Volumen a 14,73 psia y 60 °F (ft³/h)"), 617_179.0);
        near(raw(&b, "Volumen a la base del contrato (ft³/h)"), 608_528.0);
        near(raw(&b, "Número de Reynolds"), 2_051_787.0);
        near(raw(&b, "Factor de expansión (Y1)"), 0.998600);
        let (f, _) = SPEC.parse_query(ANEXO_C);
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 12);
        // Sin los tres datos del contrato, se dice cuáles faltan.
        let (mut f, _) = SPEC.parse_query(ANEXO_C);
        f.set("zb", String::new());
        assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))));
        f.set("pb", String::new());
        f.set("tb", String::new());
        assert_eq!(compute(&f, Lang::Es).unwrap()[0].rows.len(), 3);
    }

    #[test]
    fn si_and_liquid() {
        let b = run(SI_EX1, Lang::En);
        near(raw(&b, "Mass (kg/h)"), 0.397242 * 3600.0);
        near(raw(&b, "Volume at base conditions (m³/h)"), 1899.78);
        let b = run(LIQUID, Lang::Pt);
        near(raw(&b, "Massa (lb/h)"), 3296.7);
        near(raw(&b, "Volume na base (ft³/h)"), 821.368);
        assert!(!b[1].rows.iter().any(|r| r.unit.contains("Y1")));
        // Un líquido no tiene viscosidad por defecto.
        let (mut f, _) = SPEC.parse_query(LIQUID);
        f.set("mu", String::new());
        assert_eq!(compute(&f, Lang::Es), Err(Problem::Missing("mu")));
        assert!(steps(&f, Lang::Es).is_none());
    }

    #[test]
    fn uncertainty() {
        let b = run(TABLE7, Lang::Es);
        assert_eq!(get(&b, "± del caudal másico (%)"), "0,66");
        assert_eq!(get(&b, "± de Cd (%)"), "0,44");
        assert_eq!(b[1].rows.len(), 9);
        let (f, _) = SPEC.parse_query(TABLE7);
        assert_eq!(steps(&f, Lang::Es).unwrap().len(), 4);
        // Tabla 6: propileno líquido.
        let b = run(
            "?pantalla=orificio&modo=incertidumbre&ufl=liq&beta=0.5&re=603400&ed=0.05&edt=0.25&edp=0.5&erho=0.45",
            Lang::Es,
        );
        assert_eq!(get(&b, "± del caudal másico (%)"), "0,57");
        assert_eq!(b[1].rows.len(), 5);
    }

    #[test]
    fn warnings_and_problems() {
        // Orificio pequeño y β bajo, con un líquido viscoso: los tres avisos.
        let b = run(
            "?pantalla=orificio&fluido=liq&d=0.4&dt=8.071&dp=1&p=100&t=60&rho=55&mu=50",
            Lang::Es,
        );
        assert_eq!(b[0].notes.len(), 3);
        for q in [
            "?pantalla=orificio&fluido=gas&d=9&dt=8.071&dp=1&p=100&t=60&rho=0.5",
            "?pantalla=orificio&fluido=gas&d=4&dt=8.071&dp=900&p=100&t=60&rho=0.5",
            "?pantalla=orificio&fluido=gas&d=4&dt=8.071&dp=10&p=100&t=-500&rho=0.5",
        ] {
            let (f, _) = SPEC.parse_query(q);
            assert!(matches!(compute(&f, Lang::Es), Err(Problem::Bad(_))), "{q}");
        }
    }
}
