//! «Pasos del cálculo» educativos: cada paso dice qué se calcula, en qué sección de la norma
//! está, con qué datos y su resultado sin redondear, con unidad. Sin ecuaciones ni
//! coeficientes K: se cita la sección donde están (la app es pública y la norma tiene
//! licencia). Los pasos se copian como texto con tabuladores, para pegarlos en una hoja de
//! cálculo o en un informe.

use crate::form::{self, LineForm, LineVolumes, VcfForm, VcfResult};
use crate::i18n::{self, Lang, n};
use api_core::calculator::LineResult;
use api_core::d1298::Base;
use api_core::mpms11_1::T60_68;
use api_core::mpms11_1::Type1;

/// Un paso del cálculo.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// Qué se calcula.
    pub what: String,
    /// Norma y sección.
    pub section: String,
    /// Datos usados, ya con la coma o el punto del idioma.
    pub data: String,
    /// Resultado sin redondear (o redondeado, si el paso es el redondeo).
    pub value: f64,
    /// Decimales con que se muestra el valor.
    pub digits: usize,
    pub unit: String,
}

impl Step {
    /// Valor con sus decimales y el separador decimal del idioma.
    pub fn value_text(&self, lang: Lang) -> String {
        n(lang, format!("{:.*}", self.digits, self.value))
    }
}

/// Textos de los pasos, en los tres idiomas.
fn w(lang: Lang, es: &str, en: &str, pt: &str) -> String {
    match lang {
        Lang::Es => es,
        Lang::En => en,
        Lang::Pt => pt,
    }
    .to_string()
}

/// De dónde sale ρ60 en VCF, según la densidad de partida y no según la base del volumen: °API,
/// DR y kg/m³ a 60 °F solo cambian de unidad (§11.1.5.1); los kg/m³ a 15 o 20 °C se llevan a
/// 60 °F por iteración (§11.1.7.1, paso 2). Enlazada, ya viene de Gravedad API (§11.1.6.2).
fn rho60_section(lang: Lang, f: &VcfForm) -> String {
    if f.linked {
        return "MPMS 11.1 §11.1.6.2".into();
    }
    match f.kind.as_str() {
        "d15" | "d20" => format!(
            "MPMS 11.1 §11.1.7.1, {} 2 (§11.1.6.2)",
            w(lang, "paso", "step", "passo")
        ),
        _ => "MPMS 11.1 §11.1.5.1".into(),
    }
}

/// Decimales del resultado: los mismos 12 que imprimen los ejemplos de la norma.
const RAW: usize = 12;

/// Pasos de la pantalla VCF: de la densidad base a t y P (MPMS 11.1-2004 §11.1.6.1 o, con
/// base métrica, §11.1.7.1), más volumen a la base y densidad a t y P (paso 9 o 5).
pub fn vcf_steps(lang: Lang, f: &VcfForm, r: &VcfResult, volume: Option<f64>) -> Vec<Step> {
    let v = &r.vcf;
    let a = &v.alt;
    let base = form::base_from_key(&f.base);
    let metric = base != Base::F60;
    let tu = if f.t_unit == "C" { "°C" } else { "°F" };
    let pu = match f.p_unit.as_str() {
        "psig" => "psig",
        "bar" => "bar",
        _ => "kPa",
    };
    let p_text = if f.p.trim().is_empty() {
        "0"
    } else {
        f.p.trim()
    };
    let sec_name = if metric {
        "MPMS 11.1 §11.1.7.1"
    } else {
        "MPMS 11.1 §11.1.6.1"
    };
    // En métrico la norma numera distinto: paso 3 = pasos 2 a 8 del Tipo 1.
    let step = |k: u8| -> String {
        let word = match lang {
            Lang::Es => "paso",
            Lang::En => "step",
            Lang::Pt => "passo",
        };
        if metric {
            format!("{sec_name}, {word} 3 (§11.1.6.1 {word} {k})")
        } else {
            format!("{sec_name}, {word} {k}")
        }
    };
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let subgroup = i18n::subgroup_label(lang, v.subgroup);
    let mut s = vec![
        Step {
            what: w(
                lang,
                "Temperatura en °F",
                "Temperature in °F",
                "Temperatura em °F",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("t = {} {tu}", n(lang, f.t.trim())),
            value: v.t_f,
            digits: RAW,
            unit: "°F".into(),
        },
        Step {
            what: w(
                lang,
                "Presión manométrica en psig",
                "Gauge pressure in psig",
                "Pressão manométrica em psig",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("P = {} {pu}", n(lang, p_text)),
            value: v.p_psig,
            digits: RAW,
            unit: "psig".into(),
        },
        Step {
            what: w(
                lang,
                "Densidad a 60 °F (ρ60)",
                "Density at 60 °F (ρ60)",
                "Densidade a 60 °F (ρ60)",
            ),
            section: rho60_section(lang, f),
            data: w(
                lang,
                "densidad base escrita o de Gravedad API",
                "base density typed or from API Gravity",
                "densidade base digitada ou da Gravidade API",
            ),
            value: r.rho60,
            digits: RAW,
            unit: "kg/m³".into(),
        },
        Step {
            what: w(
                lang,
                "Temperatura en la escala IPTS-68 (t*)",
                "Temperature on the IPTS-68 scale (t*)",
                "Temperatura na escala IPTS-68 (t*)",
            ),
            section: format!("{}; MPMS 11.1 §11.1.5.3", step(2)),
            data: format!("t = {} °F", num(v.t_f, 4)),
            value: a.t68,
            digits: RAW,
            unit: "°F".into(),
        },
        Step {
            what: w(
                lang,
                "ρ60 en la escala IPTS-68 (ρ*)",
                "ρ60 on the IPTS-68 scale (ρ*)",
                "ρ60 na escala IPTS-68 (ρ*)",
            ),
            section: step(3),
            data: format!("ρ60 = {} kg/m³, {subgroup}", num(r.rho60, 4)),
            value: a.rho60_68,
            digits: RAW,
            unit: "kg/m³".into(),
        },
        Step {
            what: w(
                lang,
                "Coeficiente de expansión térmica a 60 °F (α60)",
                "Thermal expansion coefficient at 60 °F (α60)",
                "Coeficiente de expansão térmica a 60 °F (α60)",
            ),
            section: step(4),
            data: format!("ρ* = {} kg/m³, {subgroup}", num(a.rho60_68, 4)),
            value: a.alpha60,
            digits: RAW,
            unit: "1/°F".into(),
        },
        Step {
            what: w(
                lang,
                "Diferencia de temperatura (Δt = t* − 60,0068749 °F)",
                "Temperature difference (Δt = t* − 60.0068749 °F)",
                "Diferença de temperatura (Δt = t* − 60,0068749 °F)",
            ),
            section: step(5),
            data: format!("t* = {} °F", num(a.t68, 6)),
            value: a.t68 - T60_68,
            digits: RAW,
            unit: "°F".into(),
        },
        Step {
            what: if metric {
                w(
                    lang,
                    "CTL de 60 °F a t (CTL*)",
                    "CTL from 60 °F to t (CTL*)",
                    "CTL de 60 °F a t (CTL*)",
                )
            } else {
                w(
                    lang,
                    "CTL de 60 °F a t",
                    "CTL from 60 °F to t",
                    "CTL de 60 °F a t",
                )
            },
            section: step(5),
            data: format!("α60, Δt = {} °F", num(a.t68 - T60_68, 6)),
            value: a.ctl,
            digits: RAW,
            unit: String::new(),
        },
        Step {
            what: w(
                lang,
                "Factor de compresibilidad (Fp)",
                "Compressibility factor (Fp)",
                "Fator de compressibilidade (Fp)",
            ),
            section: step(6),
            data: format!(
                "t* = {} °F, ρ* = {} kg/m³",
                num(a.t68, 4),
                num(a.rho60_68, 4)
            ),
            value: a.fp_psi,
            digits: RAW,
            unit: "10⁻⁵/psi".into(),
        },
        Step {
            what: "CPL".into(),
            section: step(7),
            data: format!("Fp, P = {} psig", num(v.p_psig, 4)),
            value: a.cpl,
            digits: RAW,
            unit: String::new(),
        },
        Step {
            what: if metric {
                w(
                    lang,
                    "CTPL de 60 °F a t y P (CTPL*)",
                    "CTPL from 60 °F to t and P (CTPL*)",
                    "CTPL de 60 °F a t e P (CTPL*)",
                )
            } else {
                w(
                    lang,
                    "CTPL = CTL · CPL",
                    "CTPL = CTL · CPL",
                    "CTPL = CTL · CPL",
                )
            },
            section: step(8),
            data: "CTL · CPL".into(),
            value: a.ctpl,
            digits: RAW,
            unit: String::new(),
        },
    ];
    if let Some(cb) = v.ctl_base {
        let word = w(lang, "paso", "step", "passo");
        s.push(Step {
            what: format!(
                "{} {}",
                w(
                    lang,
                    "CTL de 60 °F a la base",
                    "CTL from 60 °F to base",
                    "CTL de 60 °F à base"
                ),
                base.label()
            ),
            section: format!("{sec_name}, {word} 2"),
            data: format!("ρ60, {}", base.label()),
            value: cb,
            digits: RAW,
            unit: String::new(),
        });
        s.push(Step {
            what: format!(
                "{} {} {}",
                w(lang, "CTL de la base", "CTL from base", "CTL da base"),
                base.label(),
                w(lang, "a t", "to t", "a t")
            ),
            section: format!("{sec_name}, {word} 4"),
            data: "CTL* / CTL,60".into(),
            value: v.ctl,
            digits: RAW,
            unit: String::new(),
        });
        s.push(Step {
            what: w(
                lang,
                "CTPL de la base a t y P",
                "CTPL from base to t and P",
                "CTPL da base a t e P",
            ),
            section: format!("{sec_name}, {word} 4"),
            data: "CTL · CPL".into(),
            value: v.ctpl,
            digits: RAW,
            unit: String::new(),
        });
    }
    let (word, last) = (w(lang, "paso", "step", "passo"), if metric { 5 } else { 9 });
    s.push(Step {
        what: w(
            lang,
            "CTPL redondeado (el que se reporta)",
            "Rounded CTPL (the reported one)",
            "CTPL arredondado (o reportado)",
        ),
        section: "MPMS 11.1 §11.1.5.4".into(),
        data: w(lang, "a 5 decimales", "to 5 decimals", "a 5 casas decimais"),
        value: v.ctpl_rounded,
        digits: 5,
        unit: String::new(),
    });
    s.push(Step {
        what: w(
            lang,
            "Densidad a t y P",
            "Density at t and P",
            "Densidade a t e P",
        ),
        section: format!(
            "{sec_name}, {word} {last} ({})",
            w(
                lang,
                "adenda 2, §11.1.3.9",
                "Addendum 2, §11.1.3.9",
                "adenda 2, §11.1.3.9"
            )
        ),
        data: w(
            lang,
            "ρ60 · CTPL de 60 °F a t y P, sin redondear",
            "ρ60 · CTPL from 60 °F to t and P, unrounded",
            "ρ60 · CTPL de 60 °F a t e P, sem arredondar",
        ),
        value: v.rho_tp,
        digits: RAW,
        unit: "kg/m³".into(),
    });
    if let Some(vb) = volume {
        s.push(Step {
            what: w(
                lang,
                "Volumen a la base",
                "Volume at base",
                "Volume na base",
            ),
            section: format!(
                "{sec_name}, {word} {last} ({})",
                w(
                    lang,
                    "adenda 2, §11.1.3.9",
                    "Addendum 2, §11.1.3.9",
                    "adenda 2, §11.1.3.9"
                )
            ),
            data: format!(
                "V = {} · CTPL {}",
                n(lang, f.vol.trim()),
                w(lang, "sin redondear", "unrounded", "sem arredondar")
            ),
            value: vb,
            digits: RAW,
            unit: String::new(),
        });
    }
    s
}

/// Pasos comunes del Tipo 1 (§11.1.6.1 pasos 2 a 8) a una condición: t*, ρ*, α60, Δt, CTL, Fp,
/// CPL y CTPL. `sec` es la sección y el paso de donde vienen; `tag`, lo que se agrega al nombre
/// (por ejemplo, «en el medidor»).
#[allow(clippy::too_many_arguments)]
fn type1_steps(
    lang: Lang,
    a: &Type1,
    rho60: f64,
    t_f: f64,
    p_psig: f64,
    sec: &str,
    tag: &str,
    out: &mut Vec<Step>,
) {
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let subgroup = i18n::subgroup_label(lang, a.subgroup);
    let name = |es: &str, en: &str, pt: &str| {
        let b = w(lang, es, en, pt);
        if tag.is_empty() {
            b
        } else {
            format!("{b} ({tag})")
        }
    };
    out.push(Step {
        what: name(
            "Temperatura en la escala IPTS-68 (t*)",
            "Temperature on the IPTS-68 scale (t*)",
            "Temperatura na escala IPTS-68 (t*)",
        ),
        section: format!("{sec}; MPMS 11.1 §11.1.5.3"),
        data: format!("t = {} °F", num(t_f, 4)),
        value: a.t68,
        digits: RAW,
        unit: "°F".into(),
    });
    out.push(Step {
        what: name(
            "ρ60 en la escala IPTS-68 (ρ*)",
            "ρ60 on the IPTS-68 scale (ρ*)",
            "ρ60 na escala IPTS-68 (ρ*)",
        ),
        section: sec.to_string(),
        data: format!("ρ60 = {} kg/m³, {subgroup}", num(rho60, 4)),
        value: a.rho60_68,
        digits: RAW,
        unit: "kg/m³".into(),
    });
    out.push(Step {
        what: name(
            "Coeficiente de expansión térmica a 60 °F (α60)",
            "Thermal expansion coefficient at 60 °F (α60)",
            "Coeficiente de expansão térmica a 60 °F (α60)",
        ),
        section: sec.to_string(),
        data: format!("ρ* = {} kg/m³", num(a.rho60_68, 4)),
        value: a.alpha60,
        digits: RAW,
        unit: "1/°F".into(),
    });
    out.push(Step {
        what: name(
            "Diferencia de temperatura (Δt = t* − 60,0068749 °F)",
            "Temperature difference (Δt = t* − 60.0068749 °F)",
            "Diferença de temperatura (Δt = t* − 60,0068749 °F)",
        ),
        section: sec.to_string(),
        data: format!("t* = {} °F", num(a.t68, 6)),
        value: a.t68 - T60_68,
        digits: RAW,
        unit: "°F".into(),
    });
    out.push(Step {
        what: name(
            "CTL de 60 °F a t",
            "CTL from 60 °F to t",
            "CTL de 60 °F a t",
        ),
        section: sec.to_string(),
        data: format!("α60, Δt = {} °F", num(a.t68 - T60_68, 6)),
        value: a.ctl,
        digits: RAW,
        unit: String::new(),
    });
    out.push(Step {
        what: name(
            "Factor de compresibilidad (Fp)",
            "Compressibility factor (Fp)",
            "Fator de compressibilidade (Fp)",
        ),
        section: sec.to_string(),
        data: format!(
            "t* = {} °F, ρ* = {} kg/m³",
            num(a.t68, 4),
            num(a.rho60_68, 4)
        ),
        value: a.fp_psi,
        digits: RAW,
        unit: "10⁻⁵/psi".into(),
    });
    out.push(Step {
        what: name("CPL", "CPL", "CPL"),
        section: sec.to_string(),
        data: format!("Fp, P = {} psig", num(p_psig, 4)),
        value: a.cpl,
        digits: RAW,
        unit: String::new(),
    });
    out.push(Step {
        what: name(
            "CTPL de 60 °F a t y P",
            "CTPL from 60 °F to t and P",
            "CTPL de 60 °F a t e P",
        ),
        section: sec.to_string(),
        data: "CTL · CPL".into(),
        value: a.ctpl,
        digits: RAW,
        unit: String::new(),
    });
}

/// Pasos de Densidad en línea: de la densidad medida a la base (§11.1.6.2 o §11.1.7.2) y, con
/// medidor, a su condición (§11.1.6.3 o §11.1.7.3), más los volúmenes.
pub fn line_steps(
    lang: Lang,
    f: &LineForm,
    r: &LineResult,
    vols: Option<&LineVolumes>,
) -> Vec<Step> {
    let base = r.base;
    let metric = base != Base::F60;
    let (sec2, sec3) = if metric {
        ("MPMS 11.1 §11.1.7.2", "MPMS 11.1 §11.1.7.3")
    } else {
        ("MPMS 11.1 §11.1.6.2", "MPMS 11.1 §11.1.6.3")
    };
    let word = w(lang, "paso", "step", "passo");
    // Con base 60 °F, la iteración son los pasos 2 a 7 de §11.1.6.2 y los factores, el 3; en
    // métrico, todo eso es el paso 2 de §11.1.7.2.
    let (sec_rho60, sec_factors) = if metric {
        (
            format!("{sec2}, {word} 2 (§11.1.6.2)"),
            format!("{sec2}, {word} 2 (§11.1.6.1)"),
        )
    } else {
        let range = w(lang, "pasos 2 a 7", "steps 2 to 7", "passos 2 a 7");
        (
            format!("{sec2}, {range}"),
            format!("{sec2}, {word} 3 (§11.1.6.1)"),
        )
    };
    let tu = if f.t_unit == "C" { "°C" } else { "°F" };
    let pu = match f.p_unit.as_str() {
        "psig" => "psig",
        "bar" => "bar",
        _ => "kPa",
    };
    let or0 = |x: &str| {
        if x.trim().is_empty() {
            "0".to_string()
        } else {
            x.trim().to_string()
        }
    };
    let unit = match (f.kind.as_str(), lang) {
        ("api", _) => "°API",
        ("dr", Lang::En) => "RD",
        ("dr", _) => "DR",
        _ => "kg/m³",
    };
    let mut s = vec![
        Step {
            what: w(
                lang,
                "Densidad medida en kg/m³",
                "Measured density in kg/m³",
                "Densidade medida em kg/m³",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("{} {unit}", n(lang, f.value.trim())),
            value: r.rho_obs,
            digits: RAW,
            unit: "kg/m³".into(),
        },
        Step {
            what: w(
                lang,
                "Temperatura en °F",
                "Temperature in °F",
                "Temperatura em °F",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("t = {} {tu}", n(lang, f.t.trim())),
            value: r.t_f,
            digits: RAW,
            unit: "°F".into(),
        },
        Step {
            what: w(
                lang,
                "Presión manométrica en psig",
                "Gauge pressure in psig",
                "Pressão manométrica em psig",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("P = {} {pu}", n(lang, or0(&f.p))),
            value: r.p_psig,
            digits: RAW,
            unit: "psig".into(),
        },
        Step {
            what: w(
                lang,
                "Densidad a 60 °F (ρ60), por iteración",
                "Density at 60 °F (ρ60), by iteration",
                "Densidade a 60 °F (ρ60), por iteração",
            ),
            section: sec_rho60,
            data: match (lang, r.converged) {
                (Lang::Es, true) => format!(
                    "{} iteraciones hasta el criterio de convergencia",
                    r.iterations
                ),
                (Lang::En, true) => format!(
                    "{} iterations until the convergence criterion",
                    r.iterations
                ),
                (Lang::Pt, true) => {
                    format!("{} iterações até o critério de convergência", r.iterations)
                }
                (Lang::Es, false) => format!(
                    "{} iteraciones, sin llegar al criterio de convergencia",
                    r.iterations
                ),
                (Lang::En, false) => format!(
                    "{} iterations, without meeting the convergence criterion",
                    r.iterations
                ),
                (Lang::Pt, false) => format!(
                    "{} iterações, sem chegar ao critério de convergência",
                    r.iterations
                ),
            },
            value: r.rho60,
            digits: RAW,
            unit: "kg/m³".into(),
        },
    ];
    let obs_tag = w(
        lang,
        "condición medida",
        "measured condition",
        "condição medida",
    );
    type1_steps(
        lang,
        &r.observed,
        r.rho60,
        r.t_f,
        r.p_psig,
        &sec_factors,
        &obs_tag,
        &mut s,
    );
    if let Some(cb) = r.ctl_base {
        s.push(Step {
            what: format!(
                "{} {}",
                w(
                    lang,
                    "CTL de 60 °F a la base",
                    "CTL from 60 °F to base",
                    "CTL de 60 °F à base"
                ),
                base.label()
            ),
            section: format!("{sec2}, {word} 3"),
            data: format!("ρ60, {}", base.label()),
            value: cb,
            digits: RAW,
            unit: String::new(),
        });
        s.push(Step {
            what: format!(
                "{} {}",
                w(
                    lang,
                    "Densidad a la base",
                    "Density at base",
                    "Densidade na base"
                ),
                base.label()
            ),
            section: format!("{sec2}, {word} 3"),
            data: "ρ60 · CTL,60".into(),
            value: r.rho_base,
            digits: RAW,
            unit: "kg/m³".into(),
        });
        s.push(Step {
            what: w(
                lang,
                "CTL de la condición medida a la base",
                "CTL from measured condition to base",
                "CTL da condição medida à base",
            ),
            section: format!("{sec2}, {word} 4"),
            data: "CTL* / CTL,60".into(),
            value: r.ctl,
            digits: RAW,
            unit: String::new(),
        });
        s.push(Step {
            what: w(
                lang,
                "CTPL de la condición medida a la base",
                "CTPL from measured condition to base",
                "CTPL da condição medida à base",
            ),
            section: format!("{sec2}, {word} 4"),
            data: "CTL · CPL".into(),
            value: r.ctpl,
            digits: RAW,
            unit: String::new(),
        });
    }
    s.push(Step {
        what: w(
            lang,
            "CTPL redondeado (el que se reporta)",
            "Rounded CTPL (the reported one)",
            "CTPL arredondado (o reportado)",
        ),
        section: "MPMS 11.1 §11.1.5.4".into(),
        data: w(lang, "a 5 decimales", "to 5 decimals", "a 5 casas decimais"),
        value: r.ctpl_rounded,
        digits: 5,
        unit: String::new(),
    });
    s.push(Step {
        what: w(
            lang,
            "Gravedad API a 60 °F",
            "API gravity at 60 °F",
            "Gravidade API a 60 °F",
        ),
        section: "MPMS 11.1 §11.1.5.1".into(),
        data: format!("ρ60 = {} kg/m³", n(lang, format!("{:.4}", r.rho60))),
        value: r.api60,
        digits: RAW,
        unit: "°API".into(),
    });
    if let Some(m) = &r.meter {
        let tag = w(lang, "medidor", "meter", "medidor");
        s.push(Step {
            what: w(
                lang,
                "Temperatura del medidor en °F",
                "Meter temperature in °F",
                "Temperatura do medidor em °F",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("t = {} {tu}", n(lang, f.mt.trim())),
            value: m.t_f,
            digits: RAW,
            unit: "°F".into(),
        });
        s.push(Step {
            what: w(
                lang,
                "Presión del medidor en psig",
                "Meter pressure in psig",
                "Pressão do medidor em psig",
            ),
            section: "MPMS 11.1 §11.1.5.1".into(),
            data: format!("P = {} {pu}", n(lang, or0(&f.mp))),
            value: m.p_psig,
            digits: RAW,
            unit: "psig".into(),
        });
        type1_steps(
            lang,
            &m.alt,
            r.rho60,
            m.t_f,
            m.p_psig,
            &format!("{sec3}, {word} {} (§11.1.6.1)", if metric { 3 } else { 2 }),
            &tag,
            &mut s,
        );
        if metric {
            s.push(Step {
                what: w(
                    lang,
                    "CTL de la base al medidor",
                    "CTL from base to meter",
                    "CTL da base ao medidor",
                ),
                section: format!("{sec3}, {word} 5"),
                data: "CTL* / CTL,60".into(),
                value: m.ctl,
                digits: RAW,
                unit: String::new(),
            });
            s.push(Step {
                what: w(
                    lang,
                    "CTPL de la base al medidor",
                    "CTPL from base to meter",
                    "CTPL da base ao medidor",
                ),
                section: format!("{sec3}, {word} 5"),
                data: "CTL · CPL".into(),
                value: m.ctpl,
                digits: RAW,
                unit: String::new(),
            });
        }
        s.push(Step {
            what: w(
                lang,
                "Densidad en el medidor",
                "Density at the meter",
                "Densidade no medidor",
            ),
            section: format!(
                "{sec3} ({})",
                w(
                    lang,
                    "adenda 2, §11.1.3.9",
                    "Addendum 2, §11.1.3.9",
                    "adenda 2, §11.1.3.9"
                )
            ),
            data: w(
                lang,
                "ρ60 · CTPL de 60 °F al medidor, sin redondear",
                "ρ60 · CTPL from 60 °F to the meter, unrounded",
                "ρ60 · CTPL de 60 °F ao medidor, sem arredondar",
            ),
            value: m.rho,
            digits: RAW,
            unit: "kg/m³".into(),
        });
    }
    if let Some(v) = vols {
        s.push(Step {
            what: w(
                lang,
                "Volumen a la base",
                "Volume at base",
                "Volume na base",
            ),
            section: format!(
                "{} ({})",
                if r.meter.is_some() { sec3 } else { sec2 },
                w(
                    lang,
                    "adenda 2, §11.1.3.9",
                    "Addendum 2, §11.1.3.9",
                    "adenda 2, §11.1.3.9"
                )
            ),
            data: format!(
                "V = {} · CTPL {}",
                n(lang, f.vol.trim()),
                w(lang, "sin redondear", "unrounded", "sem arredondar")
            ),
            value: v.at_base,
            digits: RAW,
            unit: String::new(),
        });
        if let Some(o) = v.other {
            s.push(Step {
                what: if v.at_meter {
                    w(
                        lang,
                        "Volumen con la densidad",
                        "Volume with the density",
                        "Volume com a densidade",
                    )
                } else {
                    w(
                        lang,
                        "Volumen en el medidor",
                        "Volume at the meter",
                        "Volume no medidor",
                    )
                },
                section: format!(
                    "{sec3} ({})",
                    w(
                        lang,
                        "adenda 2, §11.1.3.9",
                        "Addendum 2, §11.1.3.9",
                        "adenda 2, §11.1.3.9"
                    )
                ),
                data: w(
                    lang,
                    "V base / CTPL sin redondear",
                    "V base / unrounded CTPL",
                    "V base / CTPL sem arredondar",
                ),
                value: o,
                digits: RAW,
                unit: String::new(),
            });
        }
    }
    s
}

/// Pasos ya publicados de Gravedad API (nombre y valor) como `Step`, para copiarlos.
pub fn simple_steps(section: &str, rows: &[(&str, f64)]) -> Vec<Step> {
    rows.iter()
        .map(|(what, v)| Step {
            what: what.to_string(),
            section: section.to_string(),
            data: String::new(),
            value: *v,
            digits: 9,
            unit: String::new(),
        })
        .collect()
}

/// Texto para copiar: encabezado con la app, la norma y los datos, y una fila por paso con
/// columnas separadas por tabuladores (pega en columnas en Excel o Google Sheets).
pub fn to_tsv(
    lang: Lang,
    version: &str,
    norm: &str,
    inputs: &[(String, String)],
    steps: &[Step],
) -> String {
    let head = match lang {
        Lang::Es => [
            "Paso",
            "Qué se calcula",
            "Sección",
            "Datos",
            "Resultado",
            "Unidad",
        ],
        Lang::En => [
            "Step",
            "What is calculated",
            "Section",
            "Data",
            "Result",
            "Unit",
        ],
        Lang::Pt => [
            "Passo",
            "O que se calcula",
            "Seção",
            "Dados",
            "Resultado",
            "Unidade",
        ],
    };
    let (app, norm_word, data_word) = match lang {
        Lang::Es => ("Calculadora API", "Norma", "Datos"),
        Lang::En => ("API Calculator", "Standard", "Data"),
        Lang::Pt => ("Calculadora API", "Norma", "Dados"),
    };
    let clean = |s: &str| s.replace(['\t', '\n'], " ");
    let mut out = format!(
        "{app}\tBlack Dog Solutions\tv{version}\n{norm_word}\t{}\n",
        clean(norm)
    );
    for (k, v) in inputs {
        out.push_str(&format!("{data_word}\t{}\t{}\n", clean(k), clean(v)));
    }
    out.push('\n');
    out.push_str(&head.join("\t"));
    out.push('\n');
    for (i, s) in steps.iter().enumerate() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            i + 1,
            clean(&s.what),
            clean(&s.section),
            clean(&s.data),
            s.value_text(lang),
            clean(&s.unit)
        ));
    }
    out
}

/// Cadena de JavaScript con el texto, escapado, para pasarla al portapapeles.
pub fn js_string(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '<' => o.push_str("\\u003c"),
            '\u{2028}' => o.push_str("\\u2028"),
            '\u{2029}' => o.push_str("\\u2029"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_string_escapes() {
        assert_eq!(
            js_string("a\t\"b\"\n</x>"),
            "\"a\\t\\\"b\\\"\\n\\u003c/x>\""
        );
    }

    #[test]
    fn tsv_uses_tabs_and_decimal_comma() {
        let s = [Step {
            what: "CTL".into(),
            section: "§11.1.6.1".into(),
            data: "x".into(),
            value: 1.5,
            digits: 2,
            unit: String::new(),
        }];
        let t = to_tsv(
            Lang::Es,
            "0.5.6",
            "API MPMS 11.1",
            &[("t".into(), "40 °C".into())],
            &s,
        );
        assert!(t.contains("1\tCTL\t§11.1.6.1\tx\t1,50\t\n"), "{t}");
        assert!(t.starts_with("Calculadora API\tBlack Dog Solutions\tv0.5.6\n"));
        assert!(to_tsv(Lang::En, "0", "n", &[], &s).contains("\t1.50\t"));
    }

    /// §11.1.7.2 ej. 2 escrito en Densidad en línea: los pasos dan los intermedios de la norma.
    #[test]
    fn line_steps_match_norm_example_7_2_2() {
        let f = LineForm {
            value: "823.7".into(),
            t: "26.8".into(),
            p: "-5".into(),
            vol: "1000".into(),
            ..LineForm::default()
        };
        let r = f.compute().unwrap();
        let v = f.volumes(&r).map(|x| x.unwrap());
        let s = line_steps(Lang::Es, &f, &r, v.as_ref());
        let find = |what: &str| {
            s.iter()
                .find(|x| x.what.starts_with(what))
                .unwrap_or_else(|| panic!("falta «{what}»"))
                .value
        };
        for (what, want) in [
            ("Temperatura en °F", 80.24),
            ("Densidad a 60 °F", 832.024016649536),
            ("ρ60 en la escala IPTS-68", 832.026835068774),
            ("Coeficiente de expansión", 0.000492721573),
            ("CTL de 60 °F a t", 0.989995461094),
            ("Factor de compresibilidad", 0.566973846350),
            ("CTL de 60 °F a la base", 1.000492776246),
            ("Densidad a la base", 832.434018321149),
            ("CTL de la condición medida", 0.989507855128),
            ("CTPL redondeado", 0.98951),
            ("Volumen a la base", 989.507855127724),
        ] {
            let got = find(what);
            assert!(
                (got - want).abs() <= 5e-9 * want.abs().max(1.0),
                "{what}: {got} ≠ {want}"
            );
        }
    }

    /// §11.1.7.1 ej. 1 escrito en la pantalla: los pasos dan los intermedios de la norma.
    #[test]
    fn vcf_steps_match_norm_example_7_1_1() {
        let f = VcfForm {
            linked: false,
            kind: "d15".into(),
            value: "772.3".into(),
            t: "-32.8".into(),
            t_unit: "C".into(),
            p: "24.6".into(),
            p_unit: "bar".into(),
            base: "15C".into(),
            vol: "9885".into(),
            ..VcfForm::default()
        };
        let r = f.compute(None).unwrap();
        let vol = f.volume(&r.vcf).map(|v| v.unwrap());
        let s = vcf_steps(Lang::Es, &f, &r, vol);
        let want: [f64; 17] = [
            -27.04,
            356.792849987316,
            771.858049874826,
            -27.052381115706,
            771.861087987332,
            0.000572529607,
            -87.059256015706,
            1.049020399586,
            0.462386457487,
            1.001652488031,
            1.050753893241,
            1.000572579894,
            1.048420095319,
            1.050152596978,
            1.05015,
            811.032850646233,
            10380.7584211291,
        ];
        assert_eq!(s.len(), want.len());
        for (st, w) in s.iter().zip(want) {
            let tol = 5e-9 * w.abs().max(1.0);
            assert!(
                (st.value - w).abs() <= tol,
                "{}: {} ≠ {w}",
                st.what,
                st.value
            );
        }
        assert!(s.iter().all(|x| !x.section.is_empty()));
    }

    /// Las citas de los pasos dicen el paso de la norma donde está cada cosa.
    #[test]
    fn step_numbers_follow_the_standard() {
        let sections = |f: &LineForm| -> Vec<(String, String)> {
            let r = f.compute().unwrap();
            line_steps(Lang::Es, f, &r, None)
                .into_iter()
                .map(|s| (s.what, s.section))
                .collect()
        };
        let at = |v: &[(String, String)], what: &str| {
            v.iter()
                .find(|(w, _)| w.starts_with(what))
                .unwrap_or_else(|| panic!("falta «{what}»"))
                .1
                .clone()
        };
        let mut f = LineForm {
            value: "823.7".into(),
            t: "80".into(),
            t_unit: "F".into(),
            base: "60F".into(),
            mt: "90".into(),
            ..LineForm::default()
        };
        let v = sections(&f);
        assert_eq!(
            at(&v, "Densidad a 60 °F"),
            "MPMS 11.1 §11.1.6.2, pasos 2 a 7"
        );
        let obs = "CTL de 60 °F a t (condición medida)";
        let met = "CTL de 60 °F a t (medidor)";
        assert_eq!(at(&v, obs), "MPMS 11.1 §11.1.6.2, paso 3 (§11.1.6.1)");
        assert_eq!(at(&v, met), "MPMS 11.1 §11.1.6.3, paso 2 (§11.1.6.1)");
        f.base = "15C".into();
        let v = sections(&f);
        assert_eq!(
            at(&v, "Densidad a 60 °F"),
            "MPMS 11.1 §11.1.7.2, paso 2 (§11.1.6.2)"
        );
        assert_eq!(at(&v, obs), "MPMS 11.1 §11.1.7.2, paso 2 (§11.1.6.1)");
        assert_eq!(at(&v, met), "MPMS 11.1 §11.1.7.3, paso 3 (§11.1.6.1)");
        assert_eq!(
            at(&v, "CTL de la base al medidor"),
            "MPMS 11.1 §11.1.7.3, paso 5"
        );
        // VCF: ρ60 según la densidad escrita, no según la base del volumen.
        for (kind, value, base, want) in [
            (
                "d15",
                "865.2",
                "60F",
                "MPMS 11.1 §11.1.7.1, paso 2 (§11.1.6.2)",
            ),
            (
                "d15",
                "865.2",
                "15C",
                "MPMS 11.1 §11.1.7.1, paso 2 (§11.1.6.2)",
            ),
            ("api", "30", "15C", "MPMS 11.1 §11.1.5.1"),
            ("api", "30", "60F", "MPMS 11.1 §11.1.5.1"),
        ] {
            let f = VcfForm {
                linked: false,
                kind: kind.into(),
                value: value.into(),
                t: "40".into(),
                t_unit: "C".into(),
                base: base.into(),
                ..VcfForm::default()
            };
            let s = vcf_steps(Lang::Es, &f, &f.compute(None).unwrap(), None);
            assert_eq!(s[2].section, want, "{kind} {base}");
        }
    }

    /// A 60 °F la diferencia de temperatura no sale «-0,000000».
    #[test]
    fn delta_t_at_60_f_has_no_minus_zero() {
        let f = LineForm {
            value: "823.7".into(),
            t: "60".into(),
            t_unit: "F".into(),
            base: "60F".into(),
            ..LineForm::default()
        };
        let r = f.compute().unwrap();
        for s in line_steps(Lang::Es, &f, &r, None) {
            assert!(!s.data.contains("-0,000000 "), "{}: {}", s.what, s.data);
        }
    }
}
