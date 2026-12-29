//! Pantalla 4, Conversiones: unidades de API MPMS 11.1-2004 §11.1.5.1, paso de ITS-90 a
//! IPTS-68 (§11.1.5.3) y masa y volumen de API MPMS 11.5 (2009). Se escribe un valor y salen
//! los demás, redondeados como pide cada norma y sin redondear. Las conversiones de 11.1
//! cambian la unidad, no la temperatura: las densidades son en vacío y a 60 °F. Fuera de los
//! límites de §11.1.2.3 avisa sin bloquear. Cada bloque es una tarjeta con su propio cálculo
//! y sus textos.

use crate::form::{build_query, parse_num, url_decode};
use crate::i18n::{Lang, n};
use api_core::calculator::TempUnit;
use api_core::conversions::{self as cv, Alpha60, Density60, Pressure, Temperature};
use api_core::d1298::ReadingUnit;
use api_core::mpms11_1::{Group, PressureUnit, round_increment};
use api_core::mpms11_5::{self as q11_5, Densities, DensityBasis, Factors, QtyUnit};

/// Lo escrito en la pantalla. Cada bloque es independiente: uno vacío no muestra nada.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ConvForm {
    pub t: String,
    /// `C` o `F`.
    pub t_unit: String,
    pub p: String,
    /// `psig`, `kpa` o `bar`.
    pub p_unit: String,
    pub d: String,
    /// `api`, `dr` o `kgm3`.
    pub d_unit: String,
    pub a: String,
    /// `F` (1/°F) o `C` (1/°C).
    pub a_unit: String,
    /// MPMS 11.5: densidad de partida y su unidad (`api`, `dr` o `d15`).
    pub md: String,
    pub md_unit: String,
    /// Grupo de MPMS 11.1 para el VCF: `crudo`, `producto` o `lubricante`.
    pub group: String,
    /// Cantidad y su unidad (`bbl`, `gal`, `m3`, `l`, `mt`, `lt`, `st`, `kg` o `lb`).
    pub q: String,
    pub q_unit: String,
    /// Masas en vacío (`vacio`) o en aire (`aire`, peso de báscula).
    pub mass: String,
}

impl Default for ConvForm {
    fn default() -> Self {
        Self {
            t: "60".into(),
            t_unit: "F".into(),
            p: String::new(),
            p_unit: "psig".into(),
            d: String::new(),
            d_unit: "api".into(),
            a: String::new(),
            a_unit: "F".into(),
            md: String::new(),
            md_unit: "api".into(),
            group: "crudo".into(),
            q: String::new(),
            q_unit: "bbl".into(),
            mass: "vacio".into(),
        }
    }
}

/// Resultado de un bloque: vacío, el texto no es un número o la norma no lo define, o el valor.
#[derive(Debug, Clone, PartialEq)]
pub enum Out<T> {
    Empty,
    NotANumber(String),
    Invalid,
    Ok(T),
}

fn parse<T>(s: &str, f: impl FnOnce(f64) -> api_core::mpms11_1::Result<T>) -> Out<T> {
    if s.trim().is_empty() {
        return Out::Empty;
    }
    match parse_num(s) {
        None => Out::NotANumber(s.trim().to_string()),
        Some(x) => match f(x) {
            Ok(v) => Out::Ok(v),
            Err(_) => Out::Invalid,
        },
    }
}

impl ConvForm {
    pub fn temperature(&self) -> Out<Temperature> {
        let u = if self.t_unit == "C" {
            TempUnit::C
        } else {
            TempUnit::F
        };
        parse(&self.t, |x| cv::temperature(x, u))
    }

    pub fn pressure(&self) -> Out<Pressure> {
        let u = match self.p_unit.as_str() {
            "kpa" => PressureUnit::Kpa,
            "bar" => PressureUnit::Bar,
            _ => PressureUnit::Psig,
        };
        parse(&self.p, |x| cv::pressure(x, u))
    }

    pub fn density(&self) -> Out<Density60> {
        let u = match self.d_unit.as_str() {
            "dr" => ReadingUnit::RelativeDensity,
            "kgm3" => ReadingUnit::KgM3,
            _ => ReadingUnit::Api,
        };
        parse(&self.d, |x| cv::density60(x, u))
    }

    /// α60 escrito en unidades de 10⁻⁶ (como lo dan las tablas y la norma).
    pub fn alpha(&self) -> Out<Alpha60> {
        let per_c = self.a_unit == "C";
        parse(&self.a, |x| cv::alpha60(x * 1e-6, per_c))
    }

    /// MPMS 11.5: densidades a 60 °F y 15 °C con el VCF del grupo.
    pub fn densities_11_5(&self) -> Out<Densities> {
        let basis = mv_basis(&self.md_unit);
        let g = crate::form::group_from_key(&self.group);
        parse(&self.md, |x| q11_5::densities(x, basis, g))
    }

    pub fn in_air(&self) -> bool {
        self.mass == "aire"
    }

    /// MPMS 11.5: la cantidad escrita en todas las unidades (orden de `QtyUnit::ALL`).
    pub fn quantity_11_5(&self, d: &Densities) -> Out<Vec<f64>> {
        let u = qty_unit(&self.q_unit);
        parse(&self.q, |x| q11_5::convert(d, x, u, self.in_air()))
    }
}

fn mv_basis(k: &str) -> DensityBasis {
    match k {
        "dr" => DensityBasis::Rd60,
        "d15" => DensityBasis::Kgm3At15,
        _ => DensityBasis::Api60,
    }
}

/// Unidades de cantidad: clave del enlace y del desplegable, unidad y nombre corto.
pub const QTY_UNITS: [(&str, QtyUnit, &str); 9] = [
    ("bbl", QtyUnit::Bbl60, "bbl @ 60 °F"),
    ("gal", QtyUnit::Gal60, "gal @ 60 °F"),
    ("m3", QtyUnit::M3At15, "m³ @ 15 °C"),
    ("l", QtyUnit::LAt15, "L @ 15 °C"),
    ("mt", QtyUnit::Mt, "MT"),
    ("lt", QtyUnit::Lt, "LT"),
    ("st", QtyUnit::St, "ST"),
    ("kg", QtyUnit::Kg, "kg"),
    ("lb", QtyUnit::Lb, "lb"),
];

fn qty_unit(k: &str) -> QtyUnit {
    QTY_UNITS
        .iter()
        .find(|(key, _, _)| *key == k)
        .map_or(QtyUnit::Bbl60, |(_, u, _)| *u)
}

/// Tabla de MPMS 11.1 del VCF que usa 11.5: 6 (de 60 °F a 15 °C) o 54 (de 15 °C a 60 °F),
/// con la letra del grupo.
pub fn vcf_table(from_15: bool, g: Group) -> String {
    let letter = match g {
        Group::Crude => 'A',
        Group::Product => 'B',
        Group::Lubricant => 'D',
    };
    format!("{}{letter}", if from_15 { 54 } else { 6 })
}

/// Un renglón de resultado: unidad, valor redondeado (§11.1.5.4) y sin redondear.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub unit: String,
    pub rounded: String,
    pub raw: String,
}

fn row(lang: Lang, unit: &str, x: f64, inc: f64, dec: usize, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{:.dec$}", round_increment(x, inc))),
        raw: n(lang, format!("{x:.raw_dec$}")),
    }
}

/// Temperatura en °C y °F, redondeada a 0,05 °C y 0,1 °F (§11.1.5.4).
pub fn temperature_rows(lang: Lang, t: &Temperature) -> Vec<Row> {
    vec![
        row(lang, "°C", t.c, 0.05, 2, 6),
        row(lang, "°F", t.f, 0.1, 1, 6),
    ]
}

/// Presión manométrica en psig, kPa y bar, redondeada a 1 psig, 5 kPa y 0,05 bar (§11.1.5.4).
pub fn pressure_rows(lang: Lang, p: &Pressure) -> Vec<Row> {
    vec![
        row(lang, "psig", p.psig, 1.0, 0, 6),
        row(lang, "kPa", p.kpa, 5.0, 0, 6),
        row(lang, "bar", p.bar, 0.05, 2, 6),
    ]
}

/// Densidad a 60 °F en °API, DR y kg/m³, redondeada a 0,1 °API, 0,0001 y 0,1 kg/m³.
pub fn density_rows(lang: Lang, d: &Density60, rd: &'static str) -> Vec<Row> {
    vec![
        row(lang, "°API", d.api, 0.1, 1, 6),
        row(lang, rd, d.dr, 0.0001, 4, 8),
        row(lang, "kg/m³", d.kgm3, 0.1, 1, 6),
    ]
}

/// α60 en 10⁻⁶/°F y 10⁻⁶/°C, redondeado a 0,1 y 0,2 (§11.1.5.4).
pub fn alpha_rows(lang: Lang, a: &Alpha60) -> Vec<Row> {
    vec![
        row(lang, "×10⁻⁶ 1/°F", a.per_f * 1e6, 0.1, 1, 6),
        row(lang, "×10⁻⁶ 1/°C", a.per_c * 1e6, 0.2, 1, 6),
    ]
}

/// IPTS-68 con 4 decimales, como §11.1.5.2.
pub fn ipts68_rows(lang: Lang, t: &Temperature) -> Vec<Row> {
    let f4 = |x: f64| n(lang, format!("{x:.4}"));
    vec![
        Row {
            unit: "°F".into(),
            rounded: f4(t.ipts68_f),
            raw: n(lang, format!("{:.9}", t.ipts68_f)),
        },
        Row {
            unit: "°C".into(),
            rounded: f4(t.ipts68_c),
            raw: n(lang, format!("{:.9}", t.ipts68_c)),
        },
        Row {
            unit: "Δ °F".into(),
            rounded: f4(t.shift_f),
            raw: n(lang, format!("{:.9}", t.shift_f)),
        },
    ]
}

/// Un renglón de MPMS 11.5, redondeado con la mitad hacia arriba (§5.2).
fn row_11_5(lang: Lang, unit: &str, x: f64, inc: f64, raw_dec: usize) -> Row {
    let dec = (-inc.log10()).round().max(0.0) as usize;
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{:.dec$}", q11_5::round_half_up(x, inc))),
        raw: n(lang, format!("{x:.raw_dec$}")),
    }
}

/// MPMS 11.5: densidades y VCF, redondeados como la tabla 1 de 11.5.1 (°API 0,01; DR
/// 0,00001; kg/m³ 0,01; VCF 0,00001).
pub fn mv_density_rows(lang: Lang, d: &Densities, g: Group, rd: &str) -> Vec<Row> {
    let c = texts(lang);
    let vcf_label = format!(
        "VCF {} ({} {})",
        if d.vcf_from_15 {
            "15 °C → 60 °F"
        } else {
            "60 °F → 15 °C"
        },
        c.mv_table,
        vcf_table(d.vcf_from_15, g)
    );
    let vcf = n(lang, format!("{:.5}", d.vcf));
    vec![
        row_11_5(lang, "°API", d.api60, 0.01, 6),
        row_11_5(lang, &format!("{rd} 60/60 °F"), d.rd60, 0.00001, 8),
        row_11_5(lang, "kg/m³ @ 60 °F", d.kgm3_60, 0.01, 6),
        row_11_5(lang, "kg/m³ @ 15 °C", d.kgm3_15, 0.01, 6),
        Row {
            unit: vcf_label,
            rounded: vcf.clone(),
            raw: vcf,
        },
        row_11_5(
            lang,
            &format!("kg/m³ @ 15 °C, {}", c.mv_in_air),
            d.air_15(),
            0.01,
            6,
        ),
    ]
}

/// MPMS 11.5: la cantidad en cada unidad, redondeada para cantidades a granel (tabla 1).
pub fn qty_rows(lang: Lang, vals: &[f64]) -> Vec<Row> {
    QTY_UNITS
        .iter()
        .zip(vals)
        .map(|((_, u, label), x)| row_11_5(lang, label, *x, u.increment(), 6))
        .collect()
}

/// MPMS 11.5: factores de masa por volumen, con las 10 cifras significativas de la norma.
pub fn factor_rows(lang: Lang, f: &Factors) -> Vec<Row> {
    let r = |unit: &str, x: f64| Row {
        unit: unit.to_string(),
        rounded: n(lang, q11_5::significant(x, 10)),
        raw: n(lang, q11_5::significant(x, 15)),
    };
    vec![
        r("lb/gal", f.lb_per_gal),
        r("gal/lb", f.gal_per_lb),
        r("ST/bbl", f.st_per_bbl),
        r("LT/bbl", f.lt_per_bbl),
        r("MT/bbl", f.mt_per_bbl),
        r("bbl/MT", f.bbl_per_mt),
        r("MT/m³", f.mt_per_m3),
        r("m³/MT", f.m3_per_mt),
        r("L (15 °C)/bbl (60 °F)", f.l15_per_bbl60),
    ]
}

/// Textos de la pantalla.
pub struct ConvTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub temperature: &'static str,
    pub pressure: &'static str,
    pub pressure_hint: &'static str,
    pub density: &'static str,
    pub density_hint: &'static str,
    pub alpha: &'static str,
    pub alpha_hint: &'static str,
    pub value: &'static str,
    pub rounded: &'static str,
    pub raw: &'static str,
    /// Encabezado de la columna de unidades (solo para lectores de pantalla).
    pub unit_col: &'static str,
    pub ipts68: &'static str,
    pub ipts68_hint: &'static str,
    pub out_t: &'static str,
    pub out_p: &'static str,
    pub out_d: &'static str,
    pub out_a: &'static str,
    pub invalid: &'static str,
    pub cite: &'static str,
    /// Encabezado de la tabla IPTS-68 (4 decimales de §11.1.5.2).
    pub rounded_ipts: &'static str,
    pub mv_title: &'static str,
    pub mv_hint: &'static str,
    pub mv_density: &'static str,
    pub mv_group: &'static str,
    pub mv_qty: &'static str,
    pub mv_mass: &'static str,
    pub mv_vacuum: &'static str,
    pub mv_air: &'static str,
    pub mv_in_air: &'static str,
    pub mv_table: &'static str,
    pub mv_dens_head: &'static str,
    pub mv_qty_head: &'static str,
    pub mv_factors_head: &'static str,
    pub mv_rounded: &'static str,
    pub mv_sig: &'static str,
    pub mv_air_note: &'static str,
    pub mv_kg_note: &'static str,
    pub mv_bad_qty: &'static str,
    pub mv_invalid: &'static str,
    pub mv_cite: &'static str,
}

pub fn texts(lang: Lang) -> &'static ConvTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

static ES: ConvTexts = ConvTexts {
    title: "Conversiones",
    hint: "Escribe un valor y salen las demás unidades. Cambia la unidad, no la temperatura.",
    temperature: "Temperatura",
    pressure: "Presión manométrica",
    pressure_hint: "Presión manométrica: 0 es la presión atmosférica.",
    density: "Densidad a 60 °F",
    density_hint: "En vacío y a 60 °F (agua a 60 °F: 999,016 kg/m³). Para llevar una densidad a otra temperatura, usa Densidad en línea.",
    alpha: "Coeficiente de expansión térmica a 60 °F (α60)",
    alpha_hint: "En unidades de 10⁻⁶ por grado.",
    value: "Valor",
    rounded: "Redondeado (§11.1.5.4)",
    raw: "Sin redondear",
    unit_col: "Unidad",
    ipts68: "En la escala IPTS-68",
    ipts68_hint: "Los cálculos de MPMS 11.1 hacen este paso por dentro (§11.1.5.3); aquí se muestra para comprobarlo. Δ es IPTS-68 menos ITS-90.",
    out_t: "Fuera de −50 a 150 °C (−58 a 302 °F), los límites de MPMS 11.1 (§11.1.2.3).",
    out_p: "Fuera de 0 a 1500 psig (0 a 103,4 bar), los límites de MPMS 11.1 (§11.1.2.3).",
    out_d: "Fuera de 610,6 a 1163,5 kg/m³ a 60 °F, los límites de MPMS 11.1 (§11.1.2.3; lubricantes desde 800,9).",
    out_a: "Fuera de 230 a 930 ×10⁻⁶ 1/°F (414 a 1674 ×10⁻⁶ 1/°C), los límites de MPMS 11.1 (§11.1.2.3).",
    invalid: "La norma no define esa densidad.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (unidades), §11.1.5.3 (IPTS-68) y §11.1.5.4 (redondeo).",
    rounded_ipts: "4 decimales (§11.1.5.2)",
    mv_title: "Masa y volumen (MPMS 11.5)",
    mv_hint: "Pasa una cantidad entre volumen y masa o peso, y entre unidades. Los barriles y galones son a 60 °F; los m³ y litros, a 15 °C. El VCF entre las dos bases sale de MPMS 11.1 con el grupo de producto.",
    mv_density: "Densidad",
    mv_group: "Grupo de producto",
    mv_qty: "Cantidad (opcional)",
    mv_mass: "Masas",
    mv_vacuum: "En vacío (masa verdadera)",
    mv_air: "En aire (peso de báscula)",
    mv_in_air: "en aire",
    mv_table: "tabla",
    mv_dens_head: "Densidades",
    mv_qty_head: "Cantidad",
    mv_factors_head: "Factores por unidad de volumen",
    mv_rounded: "Redondeado (tabla 1)",
    mv_sig: "10 cifras",
    mv_air_note: "En aire y desde kg/m³ a 15 °C, los barriles y galones usan la densidad en aire a 60 °F y los m³ y litros la de 15 °C: sus masas pueden diferir en una parte por millón (11.5.3).",
    mv_kg_note: "El kilogramo no está en la tabla 1: se redondea a 0,1 kg, como la libra.",
    mv_bad_qty: "Escribe una cantidad mayor o igual a cero.",
    mv_invalid: "La norma no define esa densidad para el grupo elegido (MPMS 11.1 §11.1.2.3).",
    mv_cite: "API MPMS 11.5.1, 11.5.2 y 11.5.3 (2009), con el VCF de API MPMS 11.1-2004. Cantidades a granel redondeadas con la tabla 1 de 11.5.1, la mitad hacia arriba (§5.2).",
};

static EN: ConvTexts = ConvTexts {
    title: "Conversions",
    hint: "Type a value and get the other units. This changes the unit, not the temperature.",
    temperature: "Temperature",
    pressure: "Gauge pressure",
    pressure_hint: "Gauge pressure: 0 is atmospheric pressure.",
    density: "Density at 60 °F",
    density_hint: "In vacuo and at 60 °F (water at 60 °F: 999.016 kg/m³). To take a density to another temperature, use Line density.",
    alpha: "Thermal expansion coefficient at 60 °F (α60)",
    alpha_hint: "In units of 10⁻⁶ per degree.",
    value: "Value",
    rounded: "Rounded (§11.1.5.4)",
    raw: "Unrounded",
    unit_col: "Unit",
    ipts68: "On the IPTS-68 scale",
    ipts68_hint: "MPMS 11.1 calculations do this step internally (§11.1.5.3); it is shown here so you can check it. Δ is IPTS-68 minus ITS-90.",
    out_t: "Outside −50 to 150 °C (−58 to 302 °F), the MPMS 11.1 limits (§11.1.2.3).",
    out_p: "Outside 0 to 1500 psig (0 to 103.4 bar), the MPMS 11.1 limits (§11.1.2.3).",
    out_d: "Outside 610.6 to 1163.5 kg/m³ at 60 °F, the MPMS 11.1 limits (§11.1.2.3; lube oils from 800.9).",
    out_a: "Outside 230 to 930 ×10⁻⁶ 1/°F (414 to 1674 ×10⁻⁶ 1/°C), the MPMS 11.1 limits (§11.1.2.3).",
    invalid: "The standard does not define that density.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (units), §11.1.5.3 (IPTS-68) and §11.1.5.4 (rounding).",
    rounded_ipts: "4 decimals (§11.1.5.2)",
    mv_title: "Mass and volume (MPMS 11.5)",
    mv_hint: "Converts a quantity between volume and mass or weight, and between units. Barrels and gallons are at 60 °F; m³ and liters at 15 °C. The VCF between the two bases comes from MPMS 11.1 for the product group.",
    mv_density: "Density",
    mv_group: "Product group",
    mv_qty: "Quantity (optional)",
    mv_mass: "Masses",
    mv_vacuum: "In vacuo (true mass)",
    mv_air: "In air (scale weight)",
    mv_in_air: "in air",
    mv_table: "Table",
    mv_dens_head: "Densities",
    mv_qty_head: "Quantity",
    mv_factors_head: "Factors per unit volume",
    mv_rounded: "Rounded (Table 1)",
    mv_sig: "10 digits",
    mv_air_note: "In air and from kg/m³ at 15 °C, barrels and gallons use the in-air density at 60 °F and m³ and liters the one at 15 °C: their masses can differ by one part per million (11.5.3).",
    mv_kg_note: "The kilogram is not in Table 1: it is rounded to 0.1 kg, like the pound.",
    mv_bad_qty: "Type a quantity of zero or more.",
    mv_invalid: "The standard does not define that density for the chosen group (MPMS 11.1 §11.1.2.3).",
    mv_cite: "API MPMS 11.5.1, 11.5.2 and 11.5.3 (2009), with the VCF from API MPMS 11.1-2004. Bulk quantities rounded with Table 1 of 11.5.1, half up (§5.2).",
};

static PT: ConvTexts = ConvTexts {
    title: "Conversões",
    hint: "Digite um valor e saem as outras unidades. Muda a unidade, não a temperatura.",
    temperature: "Temperatura",
    pressure: "Pressão manométrica",
    pressure_hint: "Pressão manométrica: 0 é a pressão atmosférica.",
    density: "Densidade a 60 °F",
    density_hint: "No vácuo e a 60 °F (água a 60 °F: 999,016 kg/m³). Para levar uma densidade a outra temperatura, use Densidade em linha.",
    alpha: "Coeficiente de expansão térmica a 60 °F (α60)",
    alpha_hint: "Em unidades de 10⁻⁶ por grau.",
    value: "Valor",
    rounded: "Arredondado (§11.1.5.4)",
    raw: "Sem arredondar",
    unit_col: "Unidade",
    ipts68: "Na escala IPTS-68",
    ipts68_hint: "Os cálculos da MPMS 11.1 fazem este passo internamente (§11.1.5.3); aqui ele é mostrado para conferência. Δ é IPTS-68 menos ITS-90.",
    out_t: "Fora de −50 a 150 °C (−58 a 302 °F), os limites da MPMS 11.1 (§11.1.2.3).",
    out_p: "Fora de 0 a 1500 psig (0 a 103,4 bar), os limites da MPMS 11.1 (§11.1.2.3).",
    out_d: "Fora de 610,6 a 1163,5 kg/m³ a 60 °F, os limites da MPMS 11.1 (§11.1.2.3; lubrificantes desde 800,9).",
    out_a: "Fora de 230 a 930 ×10⁻⁶ 1/°F (414 a 1674 ×10⁻⁶ 1/°C), os limites da MPMS 11.1 (§11.1.2.3).",
    invalid: "A norma não define essa densidade.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (unidades), §11.1.5.3 (IPTS-68) e §11.1.5.4 (arredondamento).",
    rounded_ipts: "4 decimais (§11.1.5.2)",
    mv_title: "Massa e volume (MPMS 11.5)",
    mv_hint: "Converte uma quantidade entre volume e massa ou peso, e entre unidades. Barris e galões são a 60 °F; m³ e litros, a 15 °C. O VCF entre as duas bases vem da MPMS 11.1 com o grupo de produto.",
    mv_density: "Densidade",
    mv_group: "Grupo de produto",
    mv_qty: "Quantidade (opcional)",
    mv_mass: "Massas",
    mv_vacuum: "No vácuo (massa verdadeira)",
    mv_air: "No ar (peso de balança)",
    mv_in_air: "no ar",
    mv_table: "tabela",
    mv_dens_head: "Densidades",
    mv_qty_head: "Quantidade",
    mv_factors_head: "Fatores por unidade de volume",
    mv_rounded: "Arredondado (tabela 1)",
    mv_sig: "10 algarismos",
    mv_air_note: "No ar e a partir de kg/m³ a 15 °C, os barris e galões usam a densidade no ar a 60 °F e os m³ e litros a de 15 °C: as massas podem diferir em uma parte por milhão (11.5.3).",
    mv_kg_note: "O quilograma não está na tabela 1: é arredondado a 0,1 kg, como a libra.",
    mv_bad_qty: "Digite uma quantidade maior ou igual a zero.",
    mv_invalid: "A norma não define essa densidade para o grupo escolhido (MPMS 11.1 §11.1.2.3).",
    mv_cite: "API MPMS 11.5.1, 11.5.2 e 11.5.3 (2009), com o VCF da API MPMS 11.1-2004. Quantidades a granel arredondadas com a tabela 1 da 11.5.1, metade para cima (§5.2).",
};

/// Parámetros del enlace: `t`, `ut`, `p`, `up`, `d`, `ud`, `a` y `ua`; y para MPMS 11.5,
/// `md` y `umd` (`api`, `dr` o `d15`), `grupo`, `q` y `uq` (`bbl`, `gal`, `m3`, `l`, `mt`,
/// `lt`, `st`, `kg` o `lb`) y `masa` (`vacio` o `aire`). Ejemplo:
/// `?pantalla=conversiones&md=58.61&umd=api&grupo=producto&q=361901&uq=bbl`. Un valor que no
/// sirve se ignora y se reporta por su nombre.
pub const CONV_LINK_PARAMS: [&str; 14] = [
    "t", "ut", "p", "up", "d", "ud", "a", "ua", "md", "umd", "grupo", "q", "uq", "masa",
];

impl ConvForm {
    /// Datos borrados para escribir otro caso; quedan las unidades y el grupo.
    pub fn cleared(&self) -> Self {
        Self {
            t: String::new(),
            p: String::new(),
            d: String::new(),
            a: String::new(),
            md: String::new(),
            q: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Conversiones (lo lee `conv_from_query`).
    pub fn to_query(&self) -> String {
        build_query(&[
            ("pantalla", "conversiones"),
            ("t", &self.t),
            ("ut", &self.t_unit),
            ("p", &self.p),
            ("up", &self.p_unit),
            ("d", &self.d),
            ("ud", &self.d_unit),
            ("a", &self.a),
            ("ua", &self.a_unit),
            ("md", &self.md),
            ("umd", &self.md_unit),
            ("grupo", &self.group),
            ("q", &self.q),
            ("uq", &self.q_unit),
            ("masa", &self.mass),
        ])
    }
}

pub fn conv_from_query(query: &str) -> (ConvForm, Vec<&'static str>) {
    let mut f = ConvForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = CONV_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let ok = match name {
            "ut" | "ua" => {
                let u = v.to_uppercase();
                let ok = u == "C" || u == "F";
                if ok {
                    if name == "ut" {
                        f.t_unit = u
                    } else {
                        f.a_unit = u
                    }
                }
                ok
            }
            "up" => {
                let u = v.to_lowercase();
                let ok = matches!(u.as_str(), "psig" | "kpa" | "bar");
                if ok {
                    f.p_unit = u;
                }
                ok
            }
            "ud" => {
                let u = v.to_lowercase();
                let ok = matches!(u.as_str(), "api" | "dr" | "kgm3");
                if ok {
                    f.d_unit = u;
                }
                ok
            }
            "umd" | "grupo" | "uq" | "masa" => {
                let u = v.to_lowercase();
                let allowed: &[&str] = match name {
                    "umd" => &["api", "dr", "d15"],
                    "grupo" => &["crudo", "producto", "lubricante"],
                    "uq" => &["bbl", "gal", "m3", "l", "mt", "lt", "st", "kg", "lb"],
                    _ => &["vacio", "aire"],
                };
                let ok = allowed.contains(&u.as_str());
                if ok {
                    match name {
                        "umd" => f.md_unit = u,
                        "grupo" => f.group = u,
                        "uq" => f.q_unit = u,
                        _ => f.mass = u,
                    }
                }
                ok
            }
            field => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "t" => f.t = v,
                        "p" => f.p = v,
                        "d" => f.d = v,
                        "md" => f.md = v,
                        "q" => f.q = v,
                        _ => f.a = v,
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    (f, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(f: impl FnOnce(&mut ConvForm)) -> ConvForm {
        let mut c = ConvForm::default();
        f(&mut c);
        c
    }

    #[test]
    fn temperature_block_with_ipts68() {
        // §11.1.5.2: 14,9 °C = 58,82 °F → 58,8266 °F en IPTS-68.
        let f = form(|c| {
            c.t = "14,9".into();
            c.t_unit = "C".into();
        });
        let Out::Ok(t) = f.temperature() else {
            panic!()
        };
        let rows = temperature_rows(Lang::Es, &t);
        assert_eq!(
            (rows[0].rounded.as_str(), rows[1].rounded.as_str()),
            ("14,90", "58,8")
        );
        assert_eq!(ipts68_rows(Lang::Es, &t)[0].rounded, "58,8266");
        // 60 °F → 60,0069 °F con 4 decimales.
        let Out::Ok(t) = ConvForm::default().temperature() else {
            panic!()
        };
        assert_eq!(ipts68_rows(Lang::En, &t)[0].rounded, "60.0069");
        assert_eq!(ipts68_rows(Lang::En, &t)[2].rounded, "0.0069");
    }

    #[test]
    fn rounding_of_11_1_5_4() {
        let f = form(|c| {
            c.p = "356.792849987316".into();
            c.d = "17.785".into();
            c.a = "500".into();
        });
        let Out::Ok(p) = f.pressure() else { panic!() };
        let r = pressure_rows(Lang::En, &p);
        assert_eq!(r[0].rounded, "357");
        assert_eq!(r[1].rounded, "2460"); // 2459,99 kPa → a 5 kPa
        assert_eq!(r[2].rounded, "24.60"); // 24,6 bar (§11.1.7.1 ej. 1)
        let Out::Ok(d) = f.density() else { panic!() };
        let r = density_rows(Lang::En, &d, "RD");
        assert_eq!(r[0].rounded, "17.8");
        assert_eq!(r[2].rounded, "946.9"); // 946,918739 kg/m³ (§11.1.6.1 ej. 1)
        let Out::Ok(a) = f.alpha() else { panic!() };
        let r = alpha_rows(Lang::En, &a);
        assert_eq!(r[0].rounded, "500.0");
        assert_eq!(r[1].rounded, "900.0");
    }

    /// Valores apenas negativos: ni las unidades ni el paso a IPTS-68 dan «-0,00».
    #[test]
    fn small_negatives_have_no_minus_zero() {
        let (f, p) = conv_from_query("?pantalla=conversiones&t=-0.01&ut=C&p=-0.01&up=bar");
        assert!(p.is_empty(), "{p:?}");
        let (Out::Ok(t), Out::Ok(p)) = (f.temperature(), f.pressure()) else {
            panic!()
        };
        let mut rows = temperature_rows(Lang::Es, &t);
        rows.extend(pressure_rows(Lang::Es, &p));
        rows.extend(ipts68_rows(Lang::Es, &t));
        for r in &rows {
            for s in [&r.rounded, &r.raw] {
                let zero = s.chars().all(|c| matches!(c, '-' | '0' | ','));
                assert!(!(zero && s.starts_with('-')), "{}: {s}", r.unit);
            }
        }
        assert_eq!(rows[0].rounded, "0,00");
        assert_eq!(rows.last().unwrap().rounded, "0,0000");
    }

    /// 11.5 en aire desde °API: 57 582,812 m³ (Ec. 31 de 11.5.1), no 57 582,749.
    #[test]
    fn in_air_from_api_11_5() {
        let (f, _) =
            conv_from_query("?md=58.61&umd=api&grupo=producto&q=47160.7159&uq=st&masa=aire");
        let Out::Ok(d) = f.densities_11_5() else {
            panic!()
        };
        let Out::Ok(q) = f.quantity_11_5(&d) else {
            panic!()
        };
        assert_eq!(qty_rows(Lang::Es, &q)[2].rounded, "57582,812");
        let rows = factor_rows(Lang::En, &q11_5::factors(&d, false));
        assert_eq!(
            (rows[5].unit.as_str(), rows[5].rounded.as_str()),
            ("bbl/MT", "8.458895467")
        );
    }

    #[test]
    fn empty_bad_and_limits() {
        let f = form(|c| {
            c.p = "abc".into();
            c.d = "-200".into();
            c.t = "200".into();
            c.t_unit = "C".into();
        });
        assert_eq!(f.pressure(), Out::NotANumber("abc".into()));
        assert_eq!(f.density(), Out::Invalid);
        assert!(matches!(f.temperature(), Out::Ok(t) if !t.in_limits));
        assert_eq!(f.alpha(), Out::Empty);
    }

    /// MPMS 11.5.1: gasolina de 58,61 °API (tabla 6B), 361 901 bbl.
    #[test]
    fn mass_and_volume_11_5() {
        let (f, p) = conv_from_query(
            "?pantalla=conversiones&md=58.61&umd=api&grupo=producto&q=361901&uq=bbl",
        );
        assert!(p.is_empty(), "{p:?}");
        let Out::Ok(d) = f.densities_11_5() else {
            panic!()
        };
        let rows = mv_density_rows(Lang::Es, &d, Group::Product, "DR");
        assert_eq!(rows[3].rounded, "744,08");
        assert_eq!(rows[4].unit, "VCF 60 °F → 15 °C (tabla 6B)");
        assert_eq!(rows[4].rounded, "1,00068");
        let Out::Ok(q) = f.quantity_11_5(&d) else {
            panic!()
        };
        let rows = qty_rows(Lang::En, &q);
        assert_eq!(rows[0].unit, "bbl @ 60 °F");
        assert_eq!(rows[0].rounded, "361901.00");
        assert_eq!(rows[4].unit, "MT");
        assert_eq!(rows[4].rounded, "42783.4818");
        assert_eq!(rows[6].rounded, "47160.7159");
        let rows = factor_rows(Lang::En, &q11_5::factors(&d, false));
        assert_eq!(rows[0].rounded, "6.205421857");
        assert_eq!(rows[2].rounded, "0.1303138590");
        // 11.5.3 desde 15 °C (tabla 54B) y en aire: 10 L pesan 7,4248 kg en báscula.
        let (f, p) = conv_from_query("?md=743.57&umd=d15&grupo=producto&q=10&uq=l&masa=aire");
        assert!(p.is_empty(), "{p:?}");
        let Out::Ok(d) = f.densities_11_5() else {
            panic!()
        };
        let rows = mv_density_rows(Lang::Pt, &d, Group::Product, "DR");
        assert_eq!(rows[2].rounded, "743,06");
        assert_eq!(rows[4].unit, "VCF 15 °C → 60 °F (tabela 54B)");
        let Out::Ok(q) = f.quantity_11_5(&d) else {
            panic!()
        };
        assert!((q[7] - 7.4248).abs() < 5e-5, "kg en aire: {}", q[7]);
        // Cantidad negativa y densidad fuera del grupo.
        let (f, _) = conv_from_query("?md=400&umd=d15&q=-5");
        assert_eq!(f.densities_11_5(), Out::Invalid);
        let (f, _) = conv_from_query("?md=30&q=-5");
        let Out::Ok(d) = f.densities_11_5() else {
            panic!()
        };
        assert_eq!(f.quantity_11_5(&d), Out::Invalid);
        let (_, p) = conv_from_query("?umd=x&grupo=gas&uq=ton&masa=no");
        assert_eq!(p, vec!["umd", "grupo", "uq", "masa"]);
    }

    #[test]
    fn link_params() {
        let (f, p) = conv_from_query(
            "?pantalla=conversiones&t=14.9&ut=C&p=24.6&up=bar&d=32&ud=api&a=500&ua=F",
        );
        assert!(p.is_empty());
        assert_eq!(
            (
                f.t.as_str(),
                f.t_unit.as_str(),
                f.p_unit.as_str(),
                f.d.as_str()
            ),
            ("14.9", "C", "bar", "32")
        );
        let (_, p) = conv_from_query("?ud=litros&t=x");
        assert_eq!(p, vec!["ud", "t"]);
    }
}
