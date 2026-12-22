//! «Pasos del cálculo» educativos: cada paso dice qué se calcula, en qué sección de la norma
//! está, con qué datos y su resultado sin redondear, con unidad. Sin ecuaciones ni
//! coeficientes K: se cita la sección donde están (la app es pública y la norma tiene
//! licencia). Los pasos se copian como texto con tabuladores, para pegarlos en una hoja de
//! cálculo o en un informe.

use crate::form::{self, VcfForm, VcfResult};
use crate::i18n::{self, Lang, n};
use api_core::d1298::Base;
use api_core::mpms11_1::T60_68;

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
    let group = i18n::group_label(lang, r.group);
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
            section: if metric {
                format!("{sec_name}, {} 2", w(lang, "paso", "step", "passo"))
            } else {
                "MPMS 11.1 §11.1.5.1".into()
            },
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
            data: format!("ρ60 = {} kg/m³, {group}, {subgroup}", num(r.rho60, 4)),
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
}
