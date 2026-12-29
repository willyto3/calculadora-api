//! Pantalla 5, Tanque: cantidades estáticas en un tanque cilíndrico vertical en tierra con
//! API MPMS 12.1.1 (2019). De lo leído en la tabla de aforo (TOV y agua libre) al volumen
//! bruto y neto a la base (GSV y NSV) y al peso o la masa neta, con el CTPL de MPMS 11.1 y
//! los factores de MPMS 11.5. También la cisterna de un buque (§9.3): sin CTSh ni techo, con
//! la corrección de trimado o escora (Ec. 4).

use crate::conv::Row;
use crate::form::{build_query, group_from_key, parse_num, url_decode};
use crate::i18n::{self, Lang, n};
use crate::modules::{odd, odd_ambient, odd_liquid};
use crate::steps::Step;
use api_core::calculator::BaseKind;
use api_core::mpms11_1::Group;
use api_core::mpms11_5::round_half_up;
use api_core::mpms12_1_1::{
    self as t12, Material, Roof, Shell, TankBase, TankInput, TankResult, Tons,
};

/// Lo escrito en la pantalla.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TankForm {
    /// `60F`, `15C` o `20C`.
    pub base: String,
    /// `tierra` (tanque en tierra) o `buque` (cisterna de buque, §9.3).
    pub kind: String,
    pub tov: String,
    /// Buque: corrección de trimado o escora en volumen, con su signo.
    pub trim: String,
    pub fw: String,
    /// Densidad a la base y su unidad: `api` o `dr` con 60 °F; `d15` o `d20` con base métrica.
    pub d: String,
    pub d_unit: String,
    /// `crudo`, `producto` o `lubricante`.
    pub group: String,
    pub tl: String,
    pub sw: String,
    /// Corrección por la pared (CTSh): `si` o `no`.
    pub ctsh: String,
    /// `si` si el tanque está aislado (TSh = TL).
    pub insulated: String,
    pub ta: String,
    /// TShREF; vacío es la temperatura de la base.
    pub tref: String,
    /// `carbono`, `inox304`, `inox316`, `monel` u `otro`.
    pub material: String,
    /// Coeficiente propio, en 10⁻⁶ por grado de la base.
    pub alpha: String,
    /// Techo flotante: `no`, `fra` (ajuste escrito), `ref` (ajuste desde la °API de
    /// referencia de la tabla, Anexo C.1) o `frc` (por el peso del techo).
    pub roof: String,
    pub fra: String,
    pub api_ref: String,
    pub bbl_api: String,
    pub roof_w: String,
    /// `aire` (peso, NSW) o `vacio` (masa, NSM).
    pub mass: String,
    /// `lt`, `mt` o `st`.
    pub tons: String,
}

impl Default for TankForm {
    fn default() -> Self {
        Self {
            base: "60F".into(),
            kind: "tierra".into(),
            tov: String::new(),
            trim: String::new(),
            fw: String::new(),
            d: String::new(),
            d_unit: "api".into(),
            group: "crudo".into(),
            tl: String::new(),
            sw: String::new(),
            ctsh: "si".into(),
            insulated: "no".into(),
            ta: String::new(),
            tref: String::new(),
            material: "carbono".into(),
            alpha: String::new(),
            roof: "no".into(),
            fra: String::new(),
            api_ref: String::new(),
            bbl_api: String::new(),
            roof_w: String::new(),
            mass: "aire".into(),
            tons: "lt".into(),
        }
    }
}

/// Por qué no hay resultado todavía.
#[derive(Debug, Clone, PartialEq)]
pub enum TankProblem {
    /// Falta un dato obligatorio (la clave del texto que lo nombra).
    Missing(&'static str),
    /// El texto no es un número.
    NotANumber(String),
    /// La norma no define el caso (densidad fuera del grupo, temperatura fuera de rango…), con
    /// el límite que se pasó y su sección.
    Invalid(api_core::OutOfRange),
    /// Agua libre mayor que el TOV, valores negativos o S&W de 100 % o más.
    BadVolumes,
    /// El coeficiente propio de la pared no es mayor que cero.
    BadAlpha,
    /// La corrección del techo (o el FRA) deja el GOV negativo: el techo no flota.
    NegativeGov,
}

pub fn base_from_key(k: &str) -> TankBase {
    match k {
        "15C" => TankBase::C15,
        "20C" => TankBase::C20,
        _ => TankBase::F60,
    }
}

/// Unidades de densidad que acepta cada base (MPMS 12.1.1 Tabla 4).
pub fn density_units(base: TankBase) -> &'static [&'static str] {
    match base {
        TankBase::F60 => &["api", "dr"],
        TankBase::C15 => &["d15"],
        TankBase::C20 => &["d20"],
    }
}

pub fn vol_unit(base: TankBase) -> &'static str {
    match base {
        TankBase::F60 => "bbl",
        _ => "m³",
    }
}

pub fn temp_unit(base: TankBase) -> &'static str {
    match base {
        TankBase::F60 => "°F",
        _ => "°C",
    }
}

fn weight_unit(base: TankBase) -> &'static str {
    match base {
        TankBase::F60 => "lb",
        _ => "kg",
    }
}

fn tons_from_key(k: &str) -> Tons {
    match k {
        "mt" => Tons::Metric,
        "st" => Tons::Short,
        _ => Tons::Long,
    }
}

pub fn tons_label(t: Tons) -> &'static str {
    match t {
        Tons::Metric => "MT",
        Tons::Long => "LT",
        Tons::Short => "ST",
    }
}

fn material_from_key(k: &str, custom: Option<f64>) -> Material {
    match k {
        "inox304" => Material::Stainless304,
        "inox316" => Material::Stainless316,
        "monel" => Material::Monel,
        "otro" => Material::Custom(custom.unwrap_or(f64::NAN)),
        _ => Material::CarbonSteel,
    }
}

/// Tabla de MPMS 11.1 del CTPL (MPMS 12.1.1 Tabla 4): 6 o 24 con 60 °F, 54 con 15 °C y 60
/// con 20 °C, con la letra del grupo.
pub fn ctpl_table(base: TankBase, d_unit: &str, g: Group) -> String {
    let letter = match g {
        Group::Crude => 'A',
        Group::Product => 'B',
        Group::Lubricant => 'D',
    };
    let num = match base {
        TankBase::F60 if d_unit == "dr" => 24,
        TankBase::F60 => 6,
        TankBase::C15 => 54,
        TankBase::C20 => 60,
    };
    format!("{num}{letter}")
}

impl TankForm {
    pub fn base(&self) -> TankBase {
        base_from_key(&self.base)
    }

    /// Cambia la base. Si cambia de verdad, borra lo que va en sus unidades (volúmenes en bbl o
    /// m³, temperaturas en °F o °C, densidad, peso del techo y FRA): el mismo número tendría
    /// otro significado, como al cambiar el tipo de lectura en Gravedad API.
    pub fn set_base(&mut self, key: String) {
        if self.base != key {
            self.base = key;
            for x in [
                &mut self.tov,
                &mut self.trim,
                &mut self.fw,
                &mut self.d,
                &mut self.tl,
                &mut self.ta,
                &mut self.tref,
                &mut self.alpha,
                &mut self.fra,
                &mut self.api_ref,
                &mut self.bbl_api,
                &mut self.roof_w,
            ] {
                x.clear();
            }
        }
    }

    /// Unidad de densidad válida para la base (si no, la primera de la base).
    pub fn density_unit(&self) -> &'static str {
        let units = density_units(self.base());
        units
            .iter()
            .copied()
            .find(|u| *u == self.d_unit)
            .unwrap_or(units[0])
    }

    pub fn group(&self) -> Group {
        group_from_key(&self.group)
    }

    /// Cisterna de buque (§9.3).
    pub fn is_vessel(&self) -> bool {
        self.kind == "buque"
    }

    /// En buques no hay CTSh (§9.2.3.7).
    pub fn shell_on(&self) -> bool {
        !self.is_vessel() && self.ctsh != "no"
    }

    /// Techo que se aplica: ninguno en buques, y el de la °API de referencia solo con 60 °F.
    pub fn roof_key(&self) -> &str {
        match self.roof.as_str() {
            _ if self.is_vessel() => "no",
            "ref" if self.base() != TankBase::F60 => "no",
            k @ ("fra" | "ref" | "frc") => k,
            _ => "no",
        }
    }

    pub fn is_insulated(&self) -> bool {
        self.insulated == "si"
    }

    pub fn in_air(&self) -> bool {
        self.mass != "vacio"
    }

    pub fn tons(&self) -> Tons {
        tons_from_key(&self.tons)
    }

    /// Los datos obligatorios están vacíos: la pantalla muestra la ayuda y no un error.
    pub fn is_empty(&self) -> bool {
        [&self.tov, &self.d, &self.tl]
            .iter()
            .all(|s| s.trim().is_empty())
    }

    pub fn compute(&self) -> Result<TankResult, TankProblem> {
        let num =
            |s: &str, key: &'static str, required: bool| -> Result<Option<f64>, TankProblem> {
                if s.trim().is_empty() {
                    return if required {
                        Err(TankProblem::Missing(key))
                    } else {
                        Ok(None)
                    };
                }
                parse_num(s)
                    .map(Some)
                    .ok_or_else(|| TankProblem::NotANumber(s.trim().to_string()))
            };
        let base = self.base();
        let tov = num(&self.tov, "tov", true)?.unwrap_or(0.0);
        let trim = if self.is_vessel() {
            num(&self.trim, "trim", false)?.unwrap_or(0.0)
        } else {
            0.0
        };
        let fw = num(&self.fw, "fw", false)?.unwrap_or(0.0);
        let d = num(&self.d, "d", true)?.unwrap_or(0.0);
        let tl = num(&self.tl, "tl", true)?.unwrap_or(0.0);
        let sw = num(&self.sw, "sw", false)?.unwrap_or(0.0);
        let shell = if self.shell_on() {
            let ambient = if self.is_insulated() {
                None
            } else {
                num(&self.ta, "ta", true)?
            };
            let reference = num(&self.tref, "tref", false)?.unwrap_or(base.default_shell_ref());
            let custom = if self.material == "otro" {
                let a = num(&self.alpha, "alpha", true)?;
                if a.is_some_and(|a| a <= 0.0) {
                    return Err(TankProblem::BadAlpha);
                }
                a.map(|a| a * 1e-6)
            } else {
                None
            };
            Some(Shell {
                ambient,
                reference,
                material: material_from_key(&self.material, custom),
            })
        } else {
            None
        };
        let roof = match self.roof_key() {
            "fra" => Roof::Adjustment(num(&self.fra, "fra", true)?.unwrap_or(0.0)),
            "ref" => Roof::Reference {
                api_ref: num(&self.api_ref, "api_ref", true)?.unwrap_or(0.0),
                bbl_per_api: num(&self.bbl_api, "bbl_api", true)?.unwrap_or(0.0),
            },
            "frc" => Roof::Weight(num(&self.roof_w, "roof_w", true)?.unwrap_or(0.0)),
            _ => Roof::None,
        };
        let density_kind = match self.density_unit() {
            "dr" => BaseKind::Rd60,
            "d15" => BaseKind::D15,
            "d20" => BaseKind::D20,
            _ => BaseKind::Api60,
        };
        let input = TankInput {
            base,
            vessel: self.is_vessel(),
            tov,
            trim,
            free_water: fw,
            density: d,
            density_kind,
            group: self.group(),
            liquid_t: tl,
            shell,
            roof,
            sw_percent: sw,
            in_air: self.in_air(),
            tons: self.tons(),
        };
        if tov < 0.0 || fw < 0.0 || fw > tov + trim || !(0.0..100.0).contains(&sw) {
            return Err(TankProblem::BadVolumes);
        }
        if let Roof::Weight(w) = roof
            && w < 0.0
        {
            return Err(TankProblem::BadVolumes);
        }
        if let Roof::Reference { bbl_per_api, .. } = roof
            && bbl_per_api < 0.0
        {
            return Err(TankProblem::BadVolumes);
        }
        let r = t12::tank(&input).map_err(TankProblem::Invalid)?;
        if r.gov < 0.0 {
            // Si el techo desplaza más que el líquido, no flota: la corrección no aplica por
            // debajo de la zona crítica (MPMS 12.1.1). No se muestra un volumen negativo.
            return Err(TankProblem::NegativeGov);
        }
        Ok(r)
    }
}

fn row(lang: Lang, unit: &str, x: f64, inc: f64, raw_dec: usize) -> Row {
    let dec = (-inc.log10()).round().max(0.0) as usize;
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{:.dec$}", round_half_up(x, inc))),
        raw: n(lang, format!("{x:.raw_dec$}")),
    }
}

/// Un factor que entra redondeado a la cadena, junto a su valor sin redondear.
fn fixed(lang: Lang, unit: &str, x: f64, dec: usize, raw: f64, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{x:.dec$}")),
        raw: n(lang, format!("{raw:.raw_dec$}")),
    }
}

/// Correcciones: temperatura de la pared, CTSh, CTPL y CSW.
pub fn factor_rows(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let mut rows = Vec::new();
    if let (Some(tsh), Some(raw)) = (r.shell_t, r.shell_t_raw) {
        let label = format!("{} ({})", c.tsh, temp_unit(base));
        rows.push(fixed(lang, &label, tsh, 0, raw, 4));
        rows.push(fixed(lang, "CTSh", r.ctsh, 5, r.ctsh_raw, 7));
    }
    let table = ctpl_table(base, f.density_unit(), f.group());
    let label = format!("CTPL ({} {table})", c.table);
    rows.push(fixed(lang, &label, r.ctpl, 5, r.vcf.ctpl, 7));
    rows.push(fixed(lang, "CSW", r.csw, 5, r.csw_raw, 7));
    rows
}

/// Avisos de la pared: material fuera de las temperaturas de su coeficiente (Tabla D.1, nota a),
/// coeficiente propio lejos de los de la tabla y temperaturas que no pueden ser.
pub fn shell_notes(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<String> {
    let mut out = Vec::new();
    let Some(tsh) = r.shell_t else {
        return out;
    };
    let c = texts(lang);
    let us = f.base() == TankBase::F60;
    let tu = temp_unit(f.base());
    let to_f = |t: f64| if us { t } else { t * 1.8 + 32.0 };
    // En °C, 0, 20 y 100: los mismos límites.
    let limits = match f.material.as_str() {
        "inox304" | "inox316" => Some(if us { (32.0, 212.0) } else { (0.0, 100.0) }),
        "monel" => Some(if us { (68.0, 212.0) } else { (20.0, 100.0) }),
        _ => None,
    };
    if let Some((lo, hi)) = limits
        && !(lo..=hi).contains(&tsh)
    {
        out.push(match lang {
            Lang::Es => format!("El coeficiente de ese material vale de {lo} a {hi} {tu} y la pared sale a {tsh} {tu} (Tabla D.1)."),
            Lang::En => format!("That material's coefficient holds from {lo} to {hi} {tu} and the shell comes out at {tsh} {tu} (Table D.1)."),
            Lang::Pt => format!("O coeficiente desse material vale de {lo} a {hi} {tu} e o costado sai a {tsh} {tu} (Tabela D.1)."),
        });
    }
    // Entre 5 y 25 ×10⁻⁶ caben los metales de un tanque en las dos unidades: criterio nuestro.
    if f.material == "otro" && parse_num(&f.alpha).is_some_and(|a| !(5.0..=25.0).contains(&a)) {
        let range = n(lang, if us { "6.2 – 9.61" } else { "11.2 – 17.3" });
        out.push(match lang {
            Lang::Es => format!("Revisa el coeficiente: se escribe en millonésimas, y los de la Tabla D.1 van de {range} por {tu}."),
            Lang::En => format!("Check the coefficient: it is typed in millionths, and those of Table D.1 run from {range} per {tu}."),
            Lang::Pt => format!("Confira o coeficiente: escreve-se em milionésimos, e os da Tabela D.1 vão de {range} por {tu}."),
        });
    }
    let typed = |s: &str| parse_num(s).map(to_f);
    if !f.is_insulated() && typed(&f.ta).is_some_and(odd_ambient) {
        out.push(odd(lang, c.ta));
    }
    if typed(&f.tref).is_some_and(odd_liquid) {
        out.push(odd(lang, c.tref));
    }
    out
}

/// Volúmenes de la cadena, redondeados con la Tabla 1 (bbl .xx, m³ .xxx).
pub fn volume_rows(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let inc = base.volume_increment();
    let u = vol_unit(base);
    let mut rows = Vec::new();
    if f.is_vessel() {
        rows.push(row(
            lang,
            &format!("{} ({u})", c.tov_trimmed),
            r.tov_trimmed,
            inc,
            6,
        ));
    }
    rows.push(row(
        lang,
        &format!("TOV − {} ({u})", c.fw_short),
        r.tov_less_fw,
        inc,
        6,
    ));
    if r.shell_t.is_some() {
        rows.push(row(lang, &format!("× CTSh ({u})"), r.after_ctsh, inc, 6));
    }
    match f.roof_key() {
        "fra" | "ref" => rows.push(row(lang, &format!("FRA ({u})"), r.roof, inc, 6)),
        "frc" => rows.push(row(lang, &format!("FRC ({u})"), r.roof, inc, 6)),
        _ => {}
    }
    rows.extend([
        row(lang, &format!("GOV ({u})"), r.gov, inc, 6),
        row(lang, &format!("GSV ({u})"), r.gsv, inc, 6),
        row(lang, &format!("TCV ({u})"), r.tcv, inc, 6),
        row(lang, &format!("NSV ({u})"), r.nsv, inc, 6),
        row(lang, &format!("S&W ({u})"), r.sw_volume, inc, 6),
    ]);
    rows
}

/// Peso o masa neta, con el factor de MPMS 11.5 por unidad de volumen.
pub fn mass_rows(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let tons = tons_label(f.tons());
    let per = match base {
        TankBase::F60 => "bbl",
        TankBase::C15 => "m³ @ 15 °C",
        TankBase::C20 => "m³ @ 20 °C",
    };
    let (factor, name) = if f.in_air() {
        (c.factor_air, "NSW")
    } else {
        (c.factor_vacuum, "NSM")
    };
    vec![
        fixed(
            lang,
            &format!("{factor} ({tons}/{per})"),
            r.mass_factor,
            5,
            r.mass_factor_raw,
            7,
        ),
        row(lang, &format!("{name} ({tons})"), r.net_mass, 0.001, 6),
    ]
}

/// Pasos del cálculo: qué se calcula, dónde está en la norma, con qué datos y su valor.
pub fn tank_steps(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<Step> {
    let c = texts(lang);
    let base = f.base();
    let tu = temp_unit(base);
    let vu = vol_unit(base);
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let txt = |s: &str| n(lang, s.trim());
    let mut s = Vec::new();
    let step =
        |what: &str, section: &str, data: String, value: f64, digits: usize, unit: &str| Step {
            what: what.to_string(),
            // «Ec.», «Tabla», «y»… en el idioma de la pantalla.
            section: crate::modules::localize_cite(lang, section),
            data,
            value,
            digits,
            unit: unit.to_string(),
        };
    if let (Some(tsh), Some(alpha)) = (r.shell_t, r.alpha) {
        let (raw, sec, data) = if f.is_insulated() {
            (
                parse_num(&f.tl).unwrap_or(tsh),
                "MPMS 12.1.1 §9.2.3.3",
                format!("{} = {} {tu}", c.tl_short, txt(&f.tl)),
            )
        } else {
            let tl = parse_num(&f.tl).unwrap_or(0.0);
            let ta = parse_num(&f.ta).unwrap_or(0.0);
            (
                t12::shell_temperature(tl, ta),
                "MPMS 12.1.1 Ec. 3 (§9.2.3.2)",
                format!(
                    "{} = {} {tu}; Ta = {} {tu}",
                    c.tl_short,
                    txt(&f.tl),
                    txt(&f.ta)
                ),
            )
        };
        let reference = parse_num(&f.tref).unwrap_or(base.default_shell_ref());
        s.push(step(c.st_tsh, sec, data, raw, 4, tu));
        s.push(step(
            c.st_tsh_round,
            "MPMS 12.1.1 §6, Tabla 1",
            String::new(),
            tsh,
            0,
            tu,
        ));
        s.push(step(
            c.st_ctsh,
            "MPMS 12.1.1 Ec. 2 (§9.2.3.1)",
            format!(
                "TSh = {} {tu}; TShREF = {} {tu}; α = {} 1/{tu}",
                num(tsh, 0),
                n(lang, format!("{reference}")),
                n(lang, format!("{alpha:.8}"))
            ),
            t12::ctsh(tsh, reference, alpha),
            9,
            "",
        ));
        s.push(step(
            c.st_ctsh_round,
            "MPMS 12.1.1 §6, Tabla 1",
            String::new(),
            r.ctsh,
            5,
            "",
        ));
    }
    let fw_text = if f.fw.trim().is_empty() {
        "0".to_string()
    } else {
        txt(&f.fw)
    };
    let tov_text = if f.is_vessel() {
        let trim = if f.trim.trim().is_empty() {
            "0".to_string()
        } else {
            txt(&f.trim)
        };
        s.push(step(
            c.st_trim,
            "MPMS 12.1.1 Ec. 4 (§9.3)",
            format!("TOV = {} {vu}; {} = {trim} {vu}", txt(&f.tov), c.trim_short),
            r.tov_trimmed,
            6,
            vu,
        ));
        num(r.tov_trimmed, 2)
    } else {
        txt(&f.tov)
    };
    s.push(step(
        c.st_less_fw,
        if f.is_vessel() {
            "MPMS 12.1.1 Ec. 4 (§9.3)"
        } else {
            "MPMS 12.1.1 §9.2.2"
        },
        format!("TOV = {tov_text} {vu}; {} = {fw_text} {vu}", c.fw_short),
        r.tov_less_fw,
        6,
        vu,
    ));
    if r.shell_t.is_some() {
        s.push(step(
            c.st_times_ctsh,
            "MPMS 12.1.1 Ec. 1 (§9.2)",
            format!("CTSh = {}", num(r.ctsh, 5)),
            r.after_ctsh,
            6,
            vu,
        ));
    }
    match f.roof_key() {
        "fra" => s.push(step(
            c.st_fra,
            "MPMS 12.1.1 §9.2.4 a)",
            String::new(),
            r.roof,
            6,
            vu,
        )),
        "ref" => {
            s.push(step(
                c.st_api_obs,
                "MPMS 12.1.1 Anexo C.1, paso 1; MPMS 11.1",
                format!(
                    "{} = {} kg/m³; {} = {} {tu}",
                    c.rho_t_short,
                    num(r.vcf.rho_tp, 4),
                    c.tl_short,
                    txt(&f.tl)
                ),
                r.roof_api_obs.unwrap_or(0.0),
                1,
                "°API",
            ));
            s.push(step(
                c.st_fra_ref,
                "MPMS 12.1.1 §9.2.4 a) y Anexo C.1, paso 2",
                format!(
                    "{} = {} °API; {} = {} {vu}",
                    c.api_ref_short,
                    txt(&f.api_ref),
                    c.bbl_api_short,
                    txt(&f.bbl_api)
                ),
                r.roof,
                6,
                vu,
            ));
        }
        "frc" => {
            let du = match base {
                TankBase::F60 => "lb/gal",
                _ => "kg/m³",
            };
            s.push(step(
                c.st_frc,
                "MPMS 12.1.1 §9.2.4 b) y Anexo C.2",
                format!(
                    "{} = {} {}; {} = {} {du}; CTPL = {}",
                    c.roof_weight_short,
                    txt(&f.roof_w),
                    weight_unit(base),
                    c.air_density_short,
                    num(
                        r.roof_density.unwrap_or(0.0),
                        if base == TankBase::F60 { 3 } else { 1 }
                    ),
                    num(r.ctpl, 5)
                ),
                r.roof,
                6,
                vu,
            ));
        }
        _ => {}
    }
    s.push(step(
        c.st_gov,
        if f.is_vessel() {
            "MPMS 12.1.1 Ec. 4 (§9.3)"
        } else {
            "MPMS 12.1.1 Ec. 1 (§9.2)"
        },
        String::new(),
        r.gov,
        6,
        vu,
    ));
    let table = ctpl_table(base, f.density_unit(), f.group());
    s.push(step(
        c.st_ctpl,
        &format!("MPMS 11.1-2004, {} {table} (MPMS 12.1.1 §10.2)", c.table),
        format!("{} = {} {tu}; P = 0", c.tl_short, txt(&f.tl)),
        r.ctpl,
        5,
        "",
    ));
    s.push(step(
        c.st_gsv,
        "MPMS 12.1.1 Ec. 5 (§10.1)",
        String::new(),
        r.gsv,
        6,
        vu,
    ));
    s.push(step(
        c.st_tcv,
        "MPMS 12.1.1 Ec. 6 (§10.3)",
        String::new(),
        r.tcv,
        6,
        vu,
    ));
    let sw_text = if f.sw.trim().is_empty() {
        "0".to_string()
    } else {
        txt(&f.sw)
    };
    s.push(step(
        c.st_csw,
        "MPMS 12.1.1 Ec. 8 (§11.2)",
        format!("S&W = {sw_text} %"),
        r.csw,
        5,
        "",
    ));
    s.push(step(
        c.st_nsv,
        "MPMS 12.1.1 Ec. 7 (§11.1)",
        String::new(),
        r.nsv,
        6,
        vu,
    ));
    s.push(step(
        c.st_sw,
        "MPMS 12.1.1 Ec. 9 (§11.3)",
        String::new(),
        r.sw_volume,
        6,
        vu,
    ));
    let tons = tons_label(f.tons());
    let (what_f, what_m, eq) = if f.in_air() {
        (c.factor_air, c.st_nsw, "Ec. 10 (§12.2)")
    } else {
        (c.factor_vacuum, c.st_nsm, "Ec. 12 (§12.2)")
    };
    let (and, table6) = match lang {
        Lang::Es => ("y", "Tabla 6"),
        Lang::En => ("and", "Table 6"),
        Lang::Pt => ("e", "Tabela 6"),
    };
    let sec_f = match base {
        TankBase::F60 => format!("MPMS 11.5.1 {and} MPMS 12.1.1 {table6}"),
        TankBase::C15 => format!("MPMS 11.5.3 {and} MPMS 12.1.1 {table6}"),
        TankBase::C20 => format!("MPMS 11.5.3, MPMS 11.1 (20 °C) {and} MPMS 12.1.1 {table6}"),
    };
    s.push(step(
        what_f,
        &sec_f,
        String::new(),
        r.mass_factor,
        5,
        &format!("{tons}/{vu}"),
    ));
    s.push(step(
        what_m,
        &format!("MPMS 12.1.1 {eq}"),
        String::new(),
        r.net_mass,
        6,
        tons,
    ));
    s
}

/// Datos escritos, para el encabezado del texto que se copia.
pub fn tank_inputs(lang: Lang, f: &TankForm) -> Vec<(String, String)> {
    let c = texts(lang);
    let base = f.base();
    let mut v = vec![
        (
            c.base.to_string(),
            match base {
                TankBase::F60 => "60 °F".to_string(),
                TankBase::C15 => "15 °C".to_string(),
                TankBase::C20 => "20 °C".to_string(),
            },
        ),
        (
            c.kind.to_string(),
            if f.is_vessel() {
                c.kind_vessel.to_string()
            } else {
                c.kind_shore.to_string()
            },
        ),
        (
            "TOV".to_string(),
            format!("{} {}", n(lang, f.tov.trim()), vol_unit(base)),
        ),
        (
            c.fw_short.to_string(),
            format!("{} {}", n(lang, f.fw.trim()), vol_unit(base)),
        ),
        (
            c.density.to_string(),
            format!(
                "{} {}",
                n(lang, f.d.trim()),
                density_label(lang, f.density_unit())
            ),
        ),
        (
            c.group.to_string(),
            i18n::group_label(lang, f.group()).to_string(),
        ),
        (
            c.tl_short.to_string(),
            format!("{} {}", n(lang, f.tl.trim()), temp_unit(base)),
        ),
        ("S&W".to_string(), format!("{} %", n(lang, f.sw.trim()))),
    ];
    if f.is_vessel() {
        v.push((
            c.trim_short.to_string(),
            format!("{} {}", n(lang, f.trim.trim()), vol_unit(base)),
        ));
    }
    if f.shell_on() && !f.is_insulated() {
        v.push((
            "Ta".to_string(),
            format!("{} {}", n(lang, f.ta.trim()), temp_unit(base)),
        ));
    }
    v
}

pub fn density_label(lang: Lang, k: &str) -> String {
    match k {
        "dr" => format!("{} 60/60 °F", lang.tr().rd),
        "d15" => "kg/m³ @ 15 °C".into(),
        "d20" => "kg/m³ @ 20 °C".into(),
        _ => "°API @ 60 °F".into(),
    }
}

/// Textos de la pantalla.
pub struct TankTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub cite: &'static str,
    pub title_vessel: &'static str,
    pub hint_vessel: &'static str,
    pub cite_vessel: &'static str,
    pub kind: &'static str,
    pub kind_shore: &'static str,
    pub kind_vessel: &'static str,
    pub trim: &'static str,
    pub trim_short: &'static str,
    pub trim_hint: &'static str,
    pub tov_trimmed: &'static str,
    pub roof_ref: &'static str,
    pub api_ref: &'static str,
    pub api_ref_short: &'static str,
    pub bbl_api: &'static str,
    pub bbl_api_short: &'static str,
    pub ref_hint: &'static str,
    pub rho_t_short: &'static str,
    pub st_trim: &'static str,
    pub st_api_obs: &'static str,
    pub st_fra_ref: &'static str,
    pub base: &'static str,
    pub group: &'static str,
    pub gauge_head: &'static str,
    pub tov: &'static str,
    pub fw: &'static str,
    pub fw_short: &'static str,
    pub liquid_head: &'static str,
    pub density: &'static str,
    pub tl: &'static str,
    pub tl_short: &'static str,
    pub sw: &'static str,
    pub shell_head: &'static str,
    pub shell_apply: &'static str,
    pub yes: &'static str,
    pub no_ctsh: &'static str,
    pub shell_hint: &'static str,
    pub insulation: &'static str,
    pub not_insulated: &'static str,
    pub insulated: &'static str,
    pub insulated_hint: &'static str,
    pub ta: &'static str,
    pub tref: &'static str,
    pub tref_hint: &'static str,
    pub material: &'static str,
    pub mat_carbon: &'static str,
    pub mat_304: &'static str,
    pub mat_316: &'static str,
    pub mat_monel: &'static str,
    pub mat_other: &'static str,
    pub alpha: &'static str,
    pub roof_head: &'static str,
    pub roof_none: &'static str,
    pub roof_fra: &'static str,
    pub roof_frc: &'static str,
    pub fra: &'static str,
    pub fra_hint: &'static str,
    pub roof_weight: &'static str,
    pub roof_weight_short: &'static str,
    pub frc_hint: &'static str,
    pub mass_head: &'static str,
    pub mass_air: &'static str,
    pub mass_vacuum: &'static str,
    pub tons: &'static str,
    pub results: &'static str,
    pub empty: &'static str,
    pub factors_head: &'static str,
    pub volumes_head: &'static str,
    pub mass_result_head: &'static str,
    pub reported: &'static str,
    pub chain: &'static str,
    pub tsh: &'static str,
    pub table: &'static str,
    pub factor_air: &'static str,
    pub factor_vacuum: &'static str,
    pub air_density_short: &'static str,
    pub chain_note: &'static str,
    pub c20_note: &'static str,
    pub missing: &'static str,
    pub bad_volumes: &'static str,
    pub negative_gov: &'static str,
    pub bad_alpha: &'static str,
    pub invalid: &'static str,
    pub steps_meta: &'static str,
    pub st_tsh: &'static str,
    pub st_tsh_round: &'static str,
    pub st_ctsh: &'static str,
    pub st_ctsh_round: &'static str,
    pub st_less_fw: &'static str,
    pub st_times_ctsh: &'static str,
    pub st_fra: &'static str,
    pub st_frc: &'static str,
    pub st_gov: &'static str,
    pub st_ctpl: &'static str,
    pub st_gsv: &'static str,
    pub st_tcv: &'static str,
    pub st_csw: &'static str,
    pub st_nsv: &'static str,
    pub st_sw: &'static str,
    pub st_nsw: &'static str,
    pub st_nsm: &'static str,
}

pub fn texts(lang: Lang) -> &'static TankTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

/// Nombre del dato que falta.
pub fn missing_name(lang: Lang, key: &str) -> &'static str {
    let c = texts(lang);
    match key {
        "tov" => "TOV",
        "d" => c.density,
        "tl" => c.tl,
        "ta" => c.ta,
        "alpha" => c.alpha,
        "fra" => c.fra,
        "api_ref" => c.api_ref,
        "bbl_api" => c.bbl_api,
        "roof_w" => c.roof_weight,
        _ => c.tref,
    }
}

static ES: TankTexts = TankTexts {
    title: "Tanque en tierra",
    hint: "Lleva lo leído en la tabla de aforo (TOV y agua libre) al volumen bruto y neto a la base y al peso o la masa, en un tanque cilíndrico vertical.",
    cite: "API MPMS 12.1.1 (2019), tanques en tierra, con el CTPL de API MPMS 11.1-2004 y los factores de API MPMS 11.5.",
    title_vessel: "Cisterna de buque",
    hint_vessel: "Lleva lo leído en la tabla de la cisterna (TOV, trimado o escora y agua libre) al volumen bruto y neto a la base y al peso o la masa. En buques no hay corrección por la pared ni techo.",
    cite_vessel: "API MPMS 12.1.1 (2019) §9.3, cisternas de buque, con el CTPL de API MPMS 11.1-2004 y los factores de API MPMS 11.5.",
    kind: "Medición en",
    kind_shore: "Tanque en tierra",
    kind_vessel: "Buque",
    trim: "Corrección por trimado o escora, con su signo (opcional)",
    trim_short: "Trimado o escora",
    trim_hint: "En volumen, de las tablas del buque. Déjala vacía si ya corregiste el nivel antes de entrar a la tabla (§9.3, Ec. 4).",
    tov_trimmed: "TOV con trimado o escora",
    roof_ref: "Ajuste desde la °API de referencia",
    api_ref: "°API observada de referencia de la tabla",
    api_ref_short: "°API de referencia",
    bbl_api: "Barriles por cada 1,0 °API",
    bbl_api_short: "bbl por °API",
    ref_hint: "La tabla de aforo descontó el techo con una °API observada de referencia: por cada °API por encima se restan esos barriles y por cada °API por debajo se suman (Anexo C.1). La °API observada sale de la densidad a la temperatura del tanque, a 0,1. Solo con base 60 °F. Con el nivel en la zona crítica del techo no sirve para custodia (§9.2.4, nota 1).",
    rho_t_short: "ρ a TL",
    st_trim: "TOV más la corrección por trimado o escora",
    st_api_obs: "°API observada a la temperatura del tanque, a 0,1",
    st_fra_ref: "Ajuste del techo desde la °API de referencia (FRA)",
    base: "Base",
    group: "Grupo de producto",
    gauge_head: "Tabla de aforo",
    tov: "Volumen total observado (TOV)",
    fw: "Agua libre (opcional)",
    fw_short: "Agua libre",
    liquid_head: "Líquido",
    density: "Densidad a la base",
    tl: "Temperatura promedio del líquido",
    tl_short: "TL",
    sw: "Sedimentos y agua, % (opcional)",
    shell_head: "Pared del tanque (CTSh)",
    shell_apply: "Corrección por la pared",
    yes: "Aplicar",
    no_ctsh: "No aplicar",
    shell_hint: "Puede omitirse en tanques de 5000 bbl (795 m³) o menos y donde la diferencia con la temperatura de la tabla suele ser menor de 10 °C (§9.2.3.6).",
    insulation: "Aislamiento",
    not_insulated: "Sin aislar",
    insulated: "Aislado",
    insulated_hint: "Aislado: la pared se toma a la temperatura del líquido (§9.2.3.3).",
    ta: "Temperatura ambiente",
    tref: "Temperatura de la tabla de aforo (TShREF)",
    tref_hint: "Vacía: la temperatura de la base.",
    material: "Material",
    mat_carbon: "Acero al carbono",
    mat_304: "Acero inoxidable 304",
    mat_316: "Acero inoxidable 316",
    mat_monel: "Monel",
    mat_other: "Otro coeficiente",
    alpha: "Coeficiente lineal, ×10⁻⁶ por grado",
    roof_head: "Techo flotante",
    roof_none: "Sin techo flotante",
    roof_fra: "Ajuste (FRA)",
    roof_frc: "Corrección (FRC)",
    fra: "Ajuste del techo, con su signo",
    fra_hint: "Cuando la tabla de aforo ya descuenta el techo: el ajuste que da la tabla para la densidad del líquido a la temperatura del tanque (§9.2.4 a). Con el nivel en la zona crítica del techo no sirve para custodia (§9.2.4, nota 1).",
    roof_weight: "Peso del techo",
    roof_weight_short: "Peso del techo",
    frc_hint: "Cuando la tabla de aforo no descuenta el techo, se resta el volumen que desplaza el techo, con la densidad en aire y el CTPL (§9.2.4 b). No sirve con el nivel dentro de la zona crítica del techo.",
    mass_head: "Peso o masa",
    mass_air: "Peso en aire (NSW)",
    mass_vacuum: "Masa en vacío (NSM)",
    tons: "Toneladas",
    results: "Cantidades a la base",
    empty: "Escribe el TOV, la densidad y la temperatura del líquido para ver las cantidades.",
    factors_head: "Correcciones",
    volumes_head: "Volúmenes",
    mass_result_head: "Peso o masa neta",
    reported: "Reportado (tabla 1)",
    chain: "En la cadena",
    tsh: "Temperatura de la pared",
    table: "tabla",
    factor_air: "Densidad en aire",
    factor_vacuum: "Densidad en vacío",
    air_density_short: "densidad en aire",
    chain_note: "Los volúmenes se calculan en cadena sin redondear y solo se redondea lo que se reporta (§14.2). CTSh, CTPL y CSW entran redondeados a 5 decimales, como en los ejemplos del Anexo A.",
    c20_note: "La norma da el peso y la masa con la densidad a 15 °C: a 20 °C se usa la misma masa del volumen llevado a 15 °C con MPMS 11.1.",
    missing: "Falta",
    bad_volumes: "Revisa los volúmenes: el agua libre no puede pasar el TOV, nada puede ser negativo y el S&W va de 0 a menos de 100 %.",
    negative_gov: "Con esa corrección del techo el GOV sale negativo: el techo no está flotando. Por debajo de la zona crítica la corrección no aplica (MPMS 12.1.1).",
    bad_alpha: "El coeficiente lineal de la pared debe ser mayor que cero.",
    invalid: "La norma no define ese caso: revisa la densidad del grupo y la temperatura (MPMS 11.1 §11.1.2.3).",
    steps_meta: "Del TOV al peso o la masa neta",
    st_tsh: "Temperatura de la pared",
    st_tsh_round: "Temperatura de la pared al grado entero",
    st_ctsh: "Corrección por la temperatura de la pared (CTSh)",
    st_ctsh_round: "CTSh a 5 decimales",
    st_less_fw: "TOV menos agua libre",
    st_times_ctsh: "Por el CTSh",
    st_fra: "Ajuste del techo flotante (FRA)",
    st_frc: "Corrección del techo flotante (FRC)",
    st_gov: "Volumen bruto observado (GOV)",
    st_ctpl: "Corrección por temperatura y presión del líquido (CTPL)",
    st_gsv: "Volumen bruto a la base (GSV)",
    st_tcv: "Volumen total calculado (TCV): GSV más agua libre",
    st_csw: "Corrección por sedimentos y agua (CSW)",
    st_nsv: "Volumen neto a la base (NSV)",
    st_sw: "Volumen de sedimentos y agua",
    st_nsw: "Peso neto en aire (NSW)",
    st_nsm: "Masa neta en vacío (NSM)",
};

static EN: TankTexts = TankTexts {
    title: "Land tank",
    hint: "Takes the gauge table readings (TOV and free water) to gross and net standard volume and to weight or mass, in an upright cylindrical tank.",
    cite: "API MPMS 12.1.1 (2019), land tanks, with the CTPL from API MPMS 11.1-2004 and the factors from API MPMS 11.5.",
    title_vessel: "Vessel cargo tank",
    hint_vessel: "Takes the cargo tank table readings (TOV, trim or list and free water) to gross and net standard volume and to weight or mass. Vessels have no shell correction and no roof.",
    cite_vessel: "API MPMS 12.1.1 (2019) §9.3, vessel cargo tanks, with the CTPL from API MPMS 11.1-2004 and the factors from API MPMS 11.5.",
    kind: "Measured in",
    kind_shore: "Land tank",
    kind_vessel: "Vessel",
    trim: "Trim or list correction, with its sign (optional)",
    trim_short: "Trim or list",
    trim_hint: "As a volume, from the vessel tables. Leave it empty if the level was already corrected before entering the table (§9.3, Eq. 4).",
    tov_trimmed: "TOV with trim or list",
    roof_ref: "Adjustment from the reference API",
    api_ref: "Table reference observed API gravity",
    api_ref_short: "Reference API",
    bbl_api: "Barrels per 1.0 °API",
    bbl_api_short: "bbl per °API",
    ref_hint: "The gauge table deducted the roof at a reference observed API gravity: for each °API above it those barrels are subtracted, and for each °API below they are added (Annex C.1). The observed API comes from the density at tank temperature, to 0.1. 60 °F base only. With the level in the roof's critical zone it is not for custody transfer (§9.2.4, note 1).",
    rho_t_short: "ρ at TL",
    st_trim: "TOV plus the trim or list correction",
    st_api_obs: "Observed API gravity at tank temperature, to 0.1",
    st_fra_ref: "Floating roof adjustment from the reference API (FRA)",
    base: "Base",
    group: "Product group",
    gauge_head: "Gauge table",
    tov: "Total observed volume (TOV)",
    fw: "Free water (optional)",
    fw_short: "Free water",
    liquid_head: "Liquid",
    density: "Density at base",
    tl: "Average liquid temperature",
    tl_short: "TL",
    sw: "Sediment and water, % (optional)",
    shell_head: "Tank shell (CTSh)",
    shell_apply: "Shell correction",
    yes: "Apply",
    no_ctsh: "Do not apply",
    shell_hint: "May be omitted for tanks of 5000 bbl (795 m³) or less and where the difference from the table temperature is usually under 10 °C (§9.2.3.6).",
    insulation: "Insulation",
    not_insulated: "Uninsulated",
    insulated: "Insulated",
    insulated_hint: "Insulated: the shell is taken at the liquid temperature (§9.2.3.3).",
    ta: "Ambient temperature",
    tref: "Gauge table temperature (TShREF)",
    tref_hint: "Empty: the base temperature.",
    material: "Material",
    mat_carbon: "Carbon steel",
    mat_304: "Stainless steel 304",
    mat_316: "Stainless steel 316",
    mat_monel: "Monel",
    mat_other: "Other coefficient",
    alpha: "Linear coefficient, ×10⁻⁶ per degree",
    roof_head: "Floating roof",
    roof_none: "No floating roof",
    roof_fra: "Adjustment (FRA)",
    roof_frc: "Correction (FRC)",
    fra: "Roof adjustment, with its sign",
    fra_hint: "When the gauge table already deducts the roof: the adjustment the table gives for the liquid density at tank temperature (§9.2.4 a). With the level in the roof's critical zone it is not for custody transfer (§9.2.4, note 1).",
    roof_weight: "Roof weight",
    roof_weight_short: "Roof weight",
    frc_hint: "When the gauge table does not deduct the roof, the volume displaced by the roof is deducted, using the density in air and the CTPL (§9.2.4 b). Not valid with the level inside the roof's critical zone.",
    mass_head: "Weight or mass",
    mass_air: "Weight in air (NSW)",
    mass_vacuum: "Mass in vacuo (NSM)",
    tons: "Tons",
    results: "Standard quantities",
    empty: "Type the TOV, the density and the liquid temperature to see the quantities.",
    factors_head: "Corrections",
    volumes_head: "Volumes",
    mass_result_head: "Net weight or mass",
    reported: "Reported (Table 1)",
    chain: "In the chain",
    tsh: "Shell temperature",
    table: "Table",
    factor_air: "Density in air",
    factor_vacuum: "Density in vacuo",
    air_density_short: "density in air",
    chain_note: "Volumes are chained unrounded and only reported values are rounded (§14.2). CTSh, CTPL and CSW enter rounded to 5 decimals, as in the Annex A examples.",
    c20_note: "The standard gives weight and mass with the density at 15 °C: at 20 °C the same mass of the volume taken to 15 °C with MPMS 11.1 is used.",
    missing: "Missing",
    bad_volumes: "Check the volumes: free water cannot exceed the TOV, nothing can be negative and S&W goes from 0 to under 100 %.",
    negative_gov: "With that roof correction the GOV is negative: the roof is not floating. Below the critical zone the correction does not apply (MPMS 12.1.1).",
    bad_alpha: "The shell's linear coefficient must be greater than zero.",
    invalid: "The standard does not define that case: check the group's density and the temperature (MPMS 11.1 §11.1.2.3).",
    steps_meta: "From TOV to net weight or mass",
    st_tsh: "Shell temperature",
    st_tsh_round: "Shell temperature to the whole degree",
    st_ctsh: "Correction for the shell temperature (CTSh)",
    st_ctsh_round: "CTSh to 5 decimals",
    st_less_fw: "TOV minus free water",
    st_times_ctsh: "Times CTSh",
    st_fra: "Floating roof adjustment (FRA)",
    st_frc: "Floating roof correction (FRC)",
    st_gov: "Gross observed volume (GOV)",
    st_ctpl: "Correction for liquid temperature and pressure (CTPL)",
    st_gsv: "Gross standard volume (GSV)",
    st_tcv: "Total calculated volume (TCV): GSV plus free water",
    st_csw: "Correction for sediment and water (CSW)",
    st_nsv: "Net standard volume (NSV)",
    st_sw: "Sediment and water volume",
    st_nsw: "Net standard weight in air (NSW)",
    st_nsm: "Net standard mass in vacuo (NSM)",
};

static PT: TankTexts = TankTexts {
    title: "Tanque em terra",
    hint: "Leva o lido na tabela de arqueação (TOV e água livre) ao volume bruto e líquido na base e ao peso ou à massa, num tanque cilíndrico vertical.",
    cite: "API MPMS 12.1.1 (2019), tanques em terra, com o CTPL da API MPMS 11.1-2004 e os fatores da API MPMS 11.5.",
    title_vessel: "Tanque de carga de navio",
    hint_vessel: "Leva o lido na tabela do tanque (TOV, trim ou banda e água livre) ao volume bruto e líquido na base e ao peso ou à massa. Em navios não há correção pelo costado nem teto.",
    cite_vessel: "API MPMS 12.1.1 (2019) §9.3, tanques de navio, com o CTPL da API MPMS 11.1-2004 e os fatores da API MPMS 11.5.",
    kind: "Medição em",
    kind_shore: "Tanque em terra",
    kind_vessel: "Navio",
    trim: "Correção de trim ou banda, com seu sinal (opcional)",
    trim_short: "Trim ou banda",
    trim_hint: "Em volume, das tabelas do navio. Deixe vazia se o nível já foi corrigido antes de entrar na tabela (§9.3, Eq. 4).",
    tov_trimmed: "TOV com trim ou banda",
    roof_ref: "Ajuste pela °API de referência",
    api_ref: "°API observada de referência da tabela",
    api_ref_short: "°API de referência",
    bbl_api: "Barris por cada 1,0 °API",
    bbl_api_short: "bbl por °API",
    ref_hint: "A tabela de arqueação descontou o teto com uma °API observada de referência: para cada °API acima subtraem-se esses barris e para cada °API abaixo somam-se (Anexo C.1). A °API observada sai da densidade à temperatura do tanque, com 0,1. Só com base 60 °F. Com o nível na zona crítica do teto não serve para custódia (§9.2.4, nota 1).",
    rho_t_short: "ρ a TL",
    st_trim: "TOV mais a correção de trim ou banda",
    st_api_obs: "°API observada à temperatura do tanque, com 0,1",
    st_fra_ref: "Ajuste do teto pela °API de referência (FRA)",
    base: "Base",
    group: "Grupo de produto",
    gauge_head: "Tabela de arqueação",
    tov: "Volume total observado (TOV)",
    fw: "Água livre (opcional)",
    fw_short: "Água livre",
    liquid_head: "Líquido",
    density: "Densidade na base",
    tl: "Temperatura média do líquido",
    tl_short: "TL",
    sw: "Sedimentos e água, % (opcional)",
    shell_head: "Costado do tanque (CTSh)",
    shell_apply: "Correção pelo costado",
    yes: "Aplicar",
    no_ctsh: "Não aplicar",
    shell_hint: "Pode ser omitida em tanques de 5000 bbl (795 m³) ou menos e onde a diferença com a temperatura da tabela costuma ser menor que 10 °C (§9.2.3.6).",
    insulation: "Isolamento",
    not_insulated: "Sem isolamento",
    insulated: "Isolado",
    insulated_hint: "Isolado: o costado é tomado à temperatura do líquido (§9.2.3.3).",
    ta: "Temperatura ambiente",
    tref: "Temperatura da tabela de arqueação (TShREF)",
    tref_hint: "Vazia: a temperatura da base.",
    material: "Material",
    mat_carbon: "Aço carbono",
    mat_304: "Aço inoxidável 304",
    mat_316: "Aço inoxidável 316",
    mat_monel: "Monel",
    mat_other: "Outro coeficiente",
    alpha: "Coeficiente linear, ×10⁻⁶ por grau",
    roof_head: "Teto flutuante",
    roof_none: "Sem teto flutuante",
    roof_fra: "Ajuste (FRA)",
    roof_frc: "Correção (FRC)",
    fra: "Ajuste do teto, com seu sinal",
    fra_hint: "Quando a tabela de arqueação já desconta o teto: o ajuste que a tabela dá para a densidade do líquido à temperatura do tanque (§9.2.4 a). Com o nível na zona crítica do teto não serve para custódia (§9.2.4, nota 1).",
    roof_weight: "Peso do teto",
    roof_weight_short: "Peso do teto",
    frc_hint: "Quando a tabela de arqueação não desconta o teto, subtrai-se o volume deslocado pelo teto, com a densidade no ar e o CTPL (§9.2.4 b). Não vale com o nível dentro da zona crítica do teto.",
    mass_head: "Peso ou massa",
    mass_air: "Peso no ar (NSW)",
    mass_vacuum: "Massa no vácuo (NSM)",
    tons: "Toneladas",
    results: "Quantidades na base",
    empty: "Digite o TOV, a densidade e a temperatura do líquido para ver as quantidades.",
    factors_head: "Correções",
    volumes_head: "Volumes",
    mass_result_head: "Peso ou massa líquida",
    reported: "Reportado (tabela 1)",
    chain: "Na cadeia",
    tsh: "Temperatura do costado",
    table: "tabela",
    factor_air: "Densidade no ar",
    factor_vacuum: "Densidade no vácuo",
    air_density_short: "densidade no ar",
    chain_note: "Os volumes são calculados em cadeia sem arredondar e só se arredonda o que se reporta (§14.2). CTSh, CTPL e CSW entram arredondados a 5 decimais, como nos exemplos do Anexo A.",
    c20_note: "A norma dá o peso e a massa com a densidade a 15 °C: a 20 °C usa-se a mesma massa do volume levado a 15 °C com a MPMS 11.1.",
    missing: "Falta",
    bad_volumes: "Revise os volumes: a água livre não pode passar o TOV, nada pode ser negativo e o S&W vai de 0 a menos de 100 %.",
    negative_gov: "Com essa correção do teto o GOV fica negativo: o teto não está flutuando. Abaixo da zona crítica a correção não se aplica (MPMS 12.1.1).",
    bad_alpha: "O coeficiente linear do costado deve ser maior que zero.",
    invalid: "A norma não define esse caso: revise a densidade do grupo e a temperatura (MPMS 11.1 §11.1.2.3).",
    steps_meta: "Do TOV ao peso ou à massa líquida",
    st_tsh: "Temperatura do costado",
    st_tsh_round: "Temperatura do costado ao grau inteiro",
    st_ctsh: "Correção pela temperatura do costado (CTSh)",
    st_ctsh_round: "CTSh com 5 decimais",
    st_less_fw: "TOV menos água livre",
    st_times_ctsh: "Vezes o CTSh",
    st_fra: "Ajuste do teto flutuante (FRA)",
    st_frc: "Correção do teto flutuante (FRC)",
    st_gov: "Volume bruto observado (GOV)",
    st_ctpl: "Correção pela temperatura e pressão do líquido (CTPL)",
    st_gsv: "Volume bruto na base (GSV)",
    st_tcv: "Volume total calculado (TCV): GSV mais água livre",
    st_csw: "Correção por sedimentos e água (CSW)",
    st_nsv: "Volume líquido na base (NSV)",
    st_sw: "Volume de sedimentos e água",
    st_nsw: "Peso líquido no ar (NSW)",
    st_nsm: "Massa líquida no vácuo (NSM)",
};

/// Parámetros del enlace (`?pantalla=tanque&…`): `base` (`60F`, `15C`, `20C`), `tov`, `fw`,
/// `d`, `ud` (`api`, `dr`, `d15`, `d20`), `grupo`, `tl`, `sw`, `ctsh` (`si`, `no`),
/// `aislado` (`si`, `no`), `ta`, `tref`, `mat` (`carbono`, `inox304`, `inox316`, `monel`,
/// `otro`), `alfa`, `techo` (`no`, `fra`, `frc`), `fra`, `peso`, `masa` (`aire`, `vacio`) y
/// `ton` (`lt`, `mt`, `st`). Con `tipo=buque` (cisterna de buque) también `trim`; con
/// `techo=ref`, `apiref` y `bblapi`. Un valor que no sirve se ignora y se reporta por su nombre.
pub const TANK_LINK_PARAMS: [&str; 23] = [
    "base", "tipo", "tov", "trim", "fw", "d", "ud", "grupo", "tl", "sw", "ctsh", "aislado", "ta",
    "tref", "mat", "alfa", "techo", "fra", "apiref", "bblapi", "peso", "masa", "ton",
];

impl TankForm {
    /// Datos borrados para escribir otro caso; quedan la base, las unidades y las opciones.
    pub fn cleared(&self) -> Self {
        Self {
            tov: String::new(),
            trim: String::new(),
            fw: String::new(),
            d: String::new(),
            tl: String::new(),
            sw: String::new(),
            ta: String::new(),
            tref: String::new(),
            alpha: String::new(),
            fra: String::new(),
            api_ref: String::new(),
            bbl_api: String::new(),
            roof_w: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Tanque (lo lee `tank_from_query`).
    pub fn to_query(&self) -> String {
        build_query(&[
            ("pantalla", "tanque"),
            ("base", &self.base),
            ("tipo", &self.kind),
            ("tov", &self.tov),
            ("trim", &self.trim),
            ("fw", &self.fw),
            ("d", &self.d),
            ("ud", &self.d_unit),
            ("grupo", &self.group),
            ("tl", &self.tl),
            ("sw", &self.sw),
            ("ctsh", &self.ctsh),
            ("aislado", &self.insulated),
            ("ta", &self.ta),
            ("tref", &self.tref),
            ("mat", &self.material),
            ("alfa", &self.alpha),
            ("techo", &self.roof),
            ("fra", &self.fra),
            ("apiref", &self.api_ref),
            ("bblapi", &self.bbl_api),
            ("peso", &self.roof_w),
            ("masa", &self.mass),
            ("ton", &self.tons),
        ])
    }
}

pub fn tank_from_query(query: &str) -> (TankForm, Vec<&'static str>) {
    let mut f = TankForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = TANK_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let choice: Option<&[&str]> = match name {
            "base" => Some(&["60F", "15C", "20C"]),
            "ud" => Some(&["api", "dr", "d15", "d20"]),
            "grupo" => Some(&["crudo", "producto", "lubricante"]),
            "ctsh" | "aislado" => Some(&["si", "no"]),
            "mat" => Some(&["carbono", "inox304", "inox316", "monel", "otro"]),
            "tipo" => Some(&["tierra", "buque"]),
            "techo" => Some(&["no", "fra", "ref", "frc"]),
            "masa" => Some(&["aire", "vacio"]),
            "ton" => Some(&["lt", "mt", "st"]),
            _ => None,
        };
        let ok = match choice {
            Some(allowed) => {
                let u = if name == "base" {
                    v.to_uppercase()
                } else {
                    v.to_lowercase()
                };
                let ok = allowed.contains(&u.as_str());
                if ok {
                    match name {
                        "base" => f.base = u,
                        "ud" => f.d_unit = u,
                        "grupo" => f.group = u,
                        "ctsh" => f.ctsh = u,
                        "aislado" => f.insulated = u,
                        "mat" => f.material = u,
                        "techo" => f.roof = u,
                        "tipo" => f.kind = u,
                        "masa" => f.mass = u,
                        _ => f.tons = u,
                    }
                }
                ok
            }
            None => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match name {
                        "tov" => f.tov = v,
                        "fw" => f.fw = v,
                        "d" => f.d = v,
                        "tl" => f.tl = v,
                        "sw" => f.sw = v,
                        "ta" => f.ta = v,
                        "tref" => f.tref = v,
                        "alfa" => f.alpha = v,
                        "fra" => f.fra = v,
                        "trim" => f.trim = v,
                        "apiref" => f.api_ref = v,
                        "bblapi" => f.bbl_api = v,
                        _ => f.roof_w = v,
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    // Una unidad de densidad que no va con la base (por ejemplo kg/m³ a 15 °C con base 20 °C)
    // no se toma callada como otra: se nombra en el aviso.
    let had_ud = query
        .trim_start_matches('?')
        .split('&')
        .any(|p| p.starts_with("ud="));
    if had_ud && f.density_unit() != f.d_unit && !problems.contains(&"ud") {
        problems.push("ud");
    }
    if !problems.is_empty() {
        // Como en Gravedad API: no se calcula con datos a medias (README, «Enlaces»).
        f.tov.clear();
    }
    (f, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ejemplo A.3 de MPMS 12.1.1 por enlace.
    const A3: &str = "?pantalla=tanque&tov=435218.32&fw=154.37&d=33.7&ud=api&tl=88.3&ta=71&techo=fra&fra=37.89&sw=0.12";

    /// README, «Enlaces»: con un dato malo se avisa y no se calcula con otro valor.
    #[test]
    fn bad_link_data_do_not_compute() {
        let (f, p) = tank_from_query(
            "?pantalla=tanque&tov=435218.32&fw=abc&d=33.7&tl=88.3&ta=71&sw=1.2.3&grupo=gasolina",
        );
        assert_eq!(p, vec!["fw", "sw", "grupo"]);
        assert_eq!(f.compute(), Err(TankProblem::Missing("tov")));
    }

    /// kg/m³ a 15 °C con base 20 °C: se nombra `ud` y no se calcula como si fuera a 20 °C.
    #[test]
    fn density_unit_must_match_the_base() {
        let (f, p) =
            tank_from_query("?pantalla=tanque&base=20C&tov=5000&d=850&ud=d15&tl=30&ctsh=no");
        assert_eq!(p, vec!["ud"]);
        assert_eq!(f.compute(), Err(TankProblem::Missing("tov")));
        let (_, p) =
            tank_from_query("?pantalla=tanque&base=20C&tov=5000&d=850&ud=d20&tl=30&ctsh=no");
        assert!(p.is_empty(), "{p:?}");
    }

    /// Un techo que desplaza más que el líquido no deja un GOV negativo como resultado.
    #[test]
    fn roof_heavier_than_liquid_is_an_error() {
        let (f, p) = tank_from_query(
            "?pantalla=tanque&tov=1000&d=40.3&tl=84&ctsh=no&techo=frc&peso=1215000",
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(f.compute(), Err(TankProblem::NegativeGov));
    }

    #[test]
    fn changing_the_base_clears_values_in_its_units() {
        let (mut f, _) = tank_from_query("?pantalla=tanque&base=15C&tov=5000&d=850&tl=30&ctsh=no");
        f.set_base("15C".into());
        assert_eq!(f.tov, "5000");
        f.set_base("20C".into());
        assert!(f.tov.is_empty() && f.d.is_empty() && f.tl.is_empty());
        assert_eq!(f.compute(), Err(TankProblem::Missing("tov")));
    }

    #[test]
    fn example_a3_from_link() {
        let (f, p) = tank_from_query(A3);
        assert!(p.is_empty(), "{p:?}");
        let r = f.compute().unwrap();
        let fac = factor_rows(Lang::Es, &f, &r);
        assert_eq!(fac[0].unit, "Temperatura de la pared (°F)");
        assert_eq!(fac[0].rounded, "86");
        assert_eq!(fac[0].raw, "86,1375");
        assert_eq!(fac[1].rounded, "1,00032");
        assert_eq!(fac[1].raw, "1,0003224");
        assert_eq!(fac[2].raw, "0,9867625");
        assert_eq!(fac[2].unit, "CTPL (tabla 6A)");
        assert_eq!(fac[2].rounded, "0,98676");
        assert_eq!(fac[3].rounded, "0,99880");
        let vol = volume_rows(Lang::En, &f, &r);
        let get = |u: &str| {
            vol.iter()
                .find(|x| x.unit.starts_with(u))
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("GOV"), "435241.06");
        assert_eq!(get("GSV"), "429478.47");
        assert_eq!(get("NSV"), "428963.09");
        let m = mass_rows(Lang::En, &f, &r);
        assert_eq!(m[0].unit, "Density in air (LT/bbl)");
        assert_eq!(m[0].rounded, "0.13373");
        assert_eq!(m[0].raw, "0.1337284");
        assert_eq!(m[1].rounded, "57365.235");
        let st = tank_steps(Lang::Pt, &f, &r);
        assert!((st.first().unwrap().value - 86.1375).abs() < 1e-9);
        assert_eq!(st.last().unwrap().unit, "LT");
        // En vacío, NSM 57 438,158 LT.
        let (f, _) = tank_from_query(&format!("{A3}&masa=vacio"));
        let r = f.compute().unwrap();
        assert_eq!(mass_rows(Lang::Es, &f, &r)[1].rounded, "57438,158");
    }

    /// Anexo C.1: ajuste del techo desde la °API de referencia, por enlace.
    #[test]
    fn annex_c1_from_link() {
        let (f, p) =
            tank_from_query("?tov=100000&d=40.3&tl=84&ctsh=no&techo=ref&apiref=35.0&bblapi=24.59");
        assert!(p.is_empty(), "{p:?}");
        let r = f.compute().unwrap();
        assert_eq!(r.roof_api_obs, Some(42.4));
        let vol = volume_rows(Lang::Es, &f, &r);
        assert_eq!(
            vol.iter()
                .find(|x| x.unit.starts_with("FRA"))
                .unwrap()
                .rounded,
            "-181,97"
        );
        let st = tank_steps(Lang::Es, &f, &r);
        assert!(
            st.iter()
                .any(|s| s.unit == "°API" && (s.value - 42.4).abs() < 1e-9)
        );
        // Con base métrica el ajuste desde la referencia no se aplica.
        let (f, _) = tank_from_query(
            "?base=15C&tov=1000&d=856&tl=30&ctsh=no&techo=ref&apiref=35&bblapi=24.59",
        );
        assert_eq!(f.roof_key(), "no");
    }

    /// Ejemplo A.4 (buque) por enlace.
    #[test]
    fn example_a4_vessel_from_link() {
        let (f, p) = tank_from_query(
            "?pantalla=tanque&tipo=buque&tov=35118.65&trim=-135.72&fw=42.80&d=27.1&tl=91.1&sw=0.17&techo=fra&fra=10",
        );
        assert!(p.is_empty(), "{p:?}");
        // En buques no hay CTSh ni techo aunque el enlace los traiga.
        assert!(!f.shell_on());
        assert_eq!(f.roof_key(), "no");
        let r = f.compute().unwrap();
        let fac = factor_rows(Lang::En, &f, &r);
        assert_eq!(fac[0].rounded, "0.98659");
        assert_eq!(fac[1].rounded, "0.99830");
        let vol = volume_rows(Lang::En, &f, &r);
        let get = |u: &str| {
            vol.iter()
                .find(|x| x.unit.starts_with(u))
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("TOV with"), "34982.93");
        assert_eq!(get("GOV"), "34940.13");
        assert_eq!(get("GSV"), "34471.58");
        assert_eq!(mass_rows(Lang::En, &f, &r)[0].rounded, "0.13930");
        let st = tank_steps(Lang::Es, &f, &r);
        assert!(st.iter().any(|s| s.section == "MPMS 12.1.1 Ec. 4 (§9.3)"));
    }

    #[test]
    fn problems_and_bases() {
        assert!(TankForm::default().is_empty());
        assert_eq!(
            TankForm::default().compute(),
            Err(TankProblem::Missing("tov"))
        );
        let (f, _) = tank_from_query("?tov=100&d=30&tl=70");
        assert_eq!(f.compute().err(), Some(TankProblem::Missing("ta")));
        let (f, _) = tank_from_query("?tov=100&fw=200&d=30&tl=70&ctsh=no");
        assert_eq!(f.compute().err(), Some(TankProblem::BadVolumes));
        let (f, _) = tank_from_query("?tov=100&d=300&tl=70&ctsh=no");
        assert!(matches!(f.compute().err(), Some(TankProblem::Invalid(_))));
        // Base de 15 °C con kg/m³: tabla 54A; con 20 °C, 60A. Una unidad que no va con la base
        // se nombra en el aviso; sin `ud`, la unidad sigue a la base.
        let (_, p) = tank_from_query("?base=15C&tov=5000&d=856&ud=api&tl=31.3");
        assert_eq!(p, vec!["ud"]);
        let (f, p) = tank_from_query("?base=15C&tov=5000&d=856&tl=31.3&aislado=si&ton=mt");
        assert!(p.is_empty());
        assert_eq!(f.density_unit(), "d15");
        let r = f.compute().unwrap();
        assert_eq!(factor_rows(Lang::Es, &f, &r)[2].unit, "CTPL (tabla 54A)");
        assert_eq!(mass_rows(Lang::Es, &f, &r)[0].rounded, "0,85493");
        let (f, _) = tank_from_query("?base=20C&tov=5000&d=852&tl=31.3&ctsh=no&grupo=producto");
        let r = f.compute().unwrap();
        assert_eq!(factor_rows(Lang::Es, &f, &r)[0].unit, "CTPL (tabla 60B)");
        let (_, p) = tank_from_query("?base=10C&ud=x&tov=abc&techo=si");
        assert_eq!(p, vec!["base", "ud", "tov", "techo"]);
    }

    /// Materiales fuera de su rango (Tabla D.1, nota a), coeficiente en la escala equivocada y
    /// temperaturas imposibles: calculan, pero avisan.
    #[test]
    fn shell_warnings() {
        let notes = |q: &str| {
            let (f, p) = tank_from_query(&format!("?tov=100000&d=33.7&{q}"));
            assert!(p.is_empty(), "{p:?}");
            shell_notes(Lang::Es, &f, &f.compute().unwrap())
        };
        assert!(notes("tl=88.3&ta=71").is_empty());
        assert!(notes("tl=250&ta=70").is_empty());
        let hot = notes("tl=250&ta=70&mat=inox304");
        assert_eq!(hot.len(), 1);
        assert!(hot[0].contains("32 a 212 °F") && hot[0].contains("228 °F"));
        assert!(notes("tl=212&aislado=si&mat=inox316").is_empty());
        assert_eq!(notes("tl=60&ta=60&mat=monel").len(), 1);
        assert_eq!(notes("tl=88&ta=71&mat=otro&alfa=0.0000062").len(), 1);
        assert!(notes("tl=88&ta=71&mat=otro&alfa=6.2").is_empty());
        assert_eq!(notes("tl=88&ta=5000"), [odd(Lang::Es, ES.ta)]);
        assert_eq!(notes("tl=88&ta=71&tref=6000").len(), 1);
        let (f, _) = tank_from_query("?tov=100&d=33.7&tl=88&ta=71&mat=otro&alfa=-6.2");
        assert_eq!(f.compute(), Err(TankProblem::BadAlpha));
        // En °C los límites son 0 y 100.
        let (f, _) = tank_from_query("?base=15C&tov=1000&d=856&tl=120&aislado=si&mat=inox304");
        let t = shell_notes(Lang::En, &f, &f.compute().unwrap());
        assert!(t[0].contains("0 to 100 °C"));
    }
}
