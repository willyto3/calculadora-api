//! Pantalla 5, Tanque: cantidades estáticas en un tanque cilíndrico vertical en tierra con
//! API MPMS 12.1.1 (2019). De lo leído en la tabla de aforo (TOV y agua libre) al volumen
//! bruto y neto a la base (GSV y NSV) y al peso o la masa neta, con el CTPL de MPMS 11.1 y
//! los factores de MPMS 11.5. Los buques (trimado y escora, sin CTSh) quedan para después.

use crate::conv::Row;
use crate::form::{group_from_key, parse_num, url_decode};
use crate::i18n::{self, Lang, n};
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
    pub tov: String,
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
    /// Techo flotante: `no`, `fra` (ajuste escrito) o `frc` (por el peso del techo).
    pub roof: String,
    pub fra: String,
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
            tov: String::new(),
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
    /// La norma no define el caso (densidad fuera del grupo, temperatura fuera de rango…).
    Invalid,
    /// Agua libre mayor que el TOV, valores negativos o S&W de 100 % o más.
    BadVolumes,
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

    pub fn shell_on(&self) -> bool {
        self.ctsh != "no"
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
                num(&self.alpha, "alpha", true)?.map(|a| a * 1e-6)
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
        let roof = match self.roof.as_str() {
            "fra" => Roof::Adjustment(num(&self.fra, "fra", true)?.unwrap_or(0.0)),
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
            tov,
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
        if tov < 0.0 || fw < 0.0 || fw > tov || !(0.0..100.0).contains(&sw) {
            return Err(TankProblem::BadVolumes);
        }
        if let Roof::Weight(w) = roof
            && w < 0.0
        {
            return Err(TankProblem::BadVolumes);
        }
        t12::tank(&input).map_err(|_| TankProblem::Invalid)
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

/// Volúmenes de la cadena, redondeados con la Tabla 1 (bbl .xx, m³ .xxx).
pub fn volume_rows(lang: Lang, f: &TankForm, r: &TankResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let inc = base.volume_increment();
    let u = vol_unit(base);
    let mut rows = vec![row(
        lang,
        &format!("TOV − {} ({u})", c.fw_short),
        r.tov_less_fw,
        inc,
        6,
    )];
    if r.shell_t.is_some() {
        rows.push(row(lang, &format!("× CTSh ({u})"), r.after_ctsh, inc, 6));
    }
    match f.roof.as_str() {
        "fra" => rows.push(row(lang, &format!("FRA ({u})"), r.roof, inc, 6)),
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
            section: section.to_string(),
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
    s.push(step(
        c.st_less_fw,
        "MPMS 12.1.1 §9.2.2",
        format!(
            "TOV = {} {vu}; {} = {fw_text} {vu}",
            txt(&f.tov),
            c.fw_short
        ),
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
    match f.roof.as_str() {
        "fra" => s.push(step(
            c.st_fra,
            "MPMS 12.1.1 §9.2.4 a)",
            String::new(),
            r.roof,
            6,
            vu,
        )),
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
        "MPMS 12.1.1 Ec. 1 (§9.2)",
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
        "roof_w" => c.roof_weight,
        _ => c.tref,
    }
}

static ES: TankTexts = TankTexts {
    title: "Tanque en tierra",
    hint: "Lleva lo leído en la tabla de aforo (TOV y agua libre) al volumen bruto y neto a la base y al peso o la masa, en un tanque cilíndrico vertical.",
    cite: "API MPMS 12.1.1 (2019), tanques en tierra, con el CTPL de API MPMS 11.1-2004 y los factores de API MPMS 11.5.",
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
    fra_hint: "Cuando la tabla de aforo ya descuenta el techo: el ajuste que da la tabla para la densidad del líquido a la temperatura del tanque (§9.2.4 a).",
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
    fra_hint: "When the gauge table already deducts the roof: the adjustment the table gives for the liquid density at tank temperature (§9.2.4 a).",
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
    fra_hint: "Quando a tabela de arqueação já desconta o teto: o ajuste que a tabela dá para a densidade do líquido à temperatura do tanque (§9.2.4 a).",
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
/// `ton` (`lt`, `mt`, `st`). Un valor que no sirve se ignora y se reporta por su nombre.
pub const TANK_LINK_PARAMS: [&str; 19] = [
    "base", "tov", "fw", "d", "ud", "grupo", "tl", "sw", "ctsh", "aislado", "ta", "tref", "mat",
    "alfa", "techo", "fra", "peso", "masa", "ton",
];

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
            "techo" => Some(&["no", "fra", "frc"]),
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
    (f, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ejemplo A.3 de MPMS 12.1.1 por enlace.
    const A3: &str = "?pantalla=tanque&tov=435218.32&fw=154.37&d=33.7&ud=api&tl=88.3&ta=71&techo=fra&fra=37.89&sw=0.12";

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
        assert_eq!(f.compute().err(), Some(TankProblem::Invalid));
        // Base de 15 °C con kg/m³: tabla 54A; con 20 °C, 60A. La unidad de densidad sigue a la base.
        let (f, p) = tank_from_query("?base=15C&tov=5000&d=856&ud=api&tl=31.3&aislado=si&ton=mt");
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
}
