//! Calculadora de gravedad API (Black Dog Solutions).
//!
//! Interfaz en Dioxus 0.7 para web (WASM) y Android, sobre el núcleo `api_core`
//! (ASTM D1298-24 §10, con el paso a base de API MPMS 11.1-2004).

mod form;

use api_core::Group;
use api_core::calculator::{BaseDensities, ReadingKind, T_SPREAD_LIMIT_C};
use api_core::d1298::Base;
use dioxus::prelude::*;
use form::{ObservedForm, VcfForm};

const MAIN_CSS: Asset = asset!("/assets/main.css");
/// Logo del encabezado. Para cambiarlo, reemplaza `app/assets/logo.svg`
/// por el logo en SVG con el mismo nombre. Va en línea para que funcione
/// igual en web, en Android y en la página publicada.
const LOGO_SVG: &str = include_str!("../assets/logo.svg");
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    let obs = use_signal(ObservedForm::default);
    let vcf = use_signal(VcfForm::default);
    let incomplete = obs.read().is_incomplete();
    let result = obs.read().compute();
    let group = form::group_from_key(&obs.read().group);

    rsx! {
        document::Title { "Calculadora API · ASTM D1298 · Black Dog Solutions" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        if cfg!(feature = "mobile") {
            Splash {}
        }
        main { class: "app",
            header { class: "top",
                div { class: "logo", dangerous_inner_html: LOGO_SVG }
                div { class: "titles",
                    h1 { "Calculadora API" }
                    p { class: "sub",
                        strong { "ASTM D1298-24 (API MPMS 9.1) §10" }
                        " · con API MPMS 11.1-2004"
                    }
                }
            }
            ObservedSection { obs }
            if incomplete {
                section { class: "card results empty",
                    h2 { "Resultado a condiciones base" }
                    p { class: "hint",
                        "Selecciona el tipo de lectura e ingresa la lectura y la temperatura inicial para ver el resultado."
                    }
                }
            } else {
                match &result {
                Ok(r) => rsx! {
                    BaseResults { r: r.clone() }
                    VcfSection { vcf, rho60: r.rho60, group }
                },
                Err(e) => rsx! {
                    section { class: "card error", role: "alert", "{e}" }
                },
                }
            }
            Notes {}
        }
    }
}

/// Sección 1: datos de la lectura observada.
#[component]
fn ObservedSection(obs: Signal<ObservedForm>) -> Element {
    let f = obs.read().clone();
    let kind = form::kind_from_key(&f.kind);
    let unit_hint = match kind {
        ReadingKind::Api => "°API",
        ReadingKind::RelativeDensity => "DR",
        ReadingKind::Density15 | ReadingKind::Density20 => "kg/m³",
    };
    let t_hint = if f.t_unit == "C" { "°C" } else { "°F" };
    rsx! {
        section { class: "card",
            h2 { "1. Lectura observada" }
            label { "Tipo de lectura"
                select {
                    value: "{f.kind}",
                    onchange: move |e| obs.write().set_kind(&e.value()),
                    for k in ReadingKind::ALL {
                        option { value: form::kind_key(k), selected: k == kind, "{k.label()}" }
                    }
                }
            }
            label { "Grupo de producto (MPMS 11.1 §11.1.2.4)"
                select {
                    value: "{f.group}",
                    onchange: move |e| obs.write().group = e.value(),
                    for g in Group::ALL {
                        option { value: form::group_key(g), selected: form::group_key(g) == f.group, "{g.label()}" }
                    }
                }
            }
            // Cuadrícula 3 × 2: lectura (2 filas) | temperatura inicial y final | unidad (2 filas).
            div { class: "obs-grid",
                label { class: "g-read", "Lectura ({unit_hint})"
                    input {
                        class: "big-input",
                        r#type: "text",
                        inputmode: "decimal",
                        value: "{f.value}",
                        oninput: move |e| obs.write().value = e.value(),
                    }
                }
                label { class: "g-t1", "Temperatura inicial ({t_hint})"
                    input {
                        r#type: "text",
                        inputmode: "decimal",
                        value: "{f.t}",
                        oninput: move |e| obs.write().t = e.value(),
                    }
                }
                label { class: "g-t2", "Temperatura final ({t_hint}, opcional)"
                    input {
                        r#type: "text",
                        inputmode: "decimal",
                        placeholder: "igual a la inicial",
                        value: "{f.t2}",
                        oninput: move |e| obs.write().t2 = e.value(),
                    }
                }
                div { class: "g-unit", role: "group", aria_label: "Unidad de temperatura",
                    span { class: "g-unit-label", "Unidad" }
                    for (key , label) in [("F", "°F"), ("C", "°C")] {
                        button {
                            r#type: "button",
                            class: if f.t_unit == key { "unit-btn on" } else { "unit-btn" },
                            aria_pressed: f.t_unit == key,
                            onclick: move |_| obs.write().t_unit = key.to_string(),
                            "{label}"
                        }
                    }
                }
            }
            p { class: "hint",
                "Temperatura antes y después de leer el hidrómetro. Se corrigen con el certificado del termómetro y se usa su promedio (D1298 §10). Si difieren más de 0.05 °C, la norma pide repetir la medición (§9)."
            }
            label { class: "check",
                input {
                    r#type: "checkbox",
                    checked: f.glass,
                    onchange: move |e| obs.write().glass = e.checked(),
                }
                "Hidrómetro de vidrio: aplicar corrección del vidrio (HYC, D1298 §10)"
            }
            details {
                summary { "Correcciones de menisco y/o certificados (opcional)" }
                div { class: "row",
                    label { "Menisco ({unit_hint})"
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: "0",
                            value: "{f.meniscus}",
                            oninput: move |e| obs.write().meniscus = e.value(),
                        }
                    }
                    label { "Certificado del hidrómetro ({unit_hint})"
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: "0",
                            value: "{f.cert}",
                            oninput: move |e| obs.write().cert = e.value(),
                        }
                    }
                    label { "Certificado del termómetro ({t_hint})"
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: "0",
                            value: "{f.therm}",
                            oninput: move |e| obs.write().therm = e.value(),
                        }
                    }
                }
                p { class: "hint",
                    "Menisco solo para líquidos opacos (D1298 §9, Tabla 1). El menisco y el certificado del hidrómetro se suman a la lectura; el certificado del termómetro se suma a la temperatura observada (D1298 §10). Escribe cada corrección con su signo."
                }
            }
        }
    }
}

/// Resultados a condiciones base.
#[component]
fn BaseResults(r: BaseDensities) -> Element {
    let route = match (r.d1298.is_some(), r.base) {
        (true, Base::F60) => "D1298-24 §10.4 (pasos 1–4) + MPMS 11.1-2004 §11.1.6.2",
        (true, _) => "D1298-24 §10.4 (pasos 1–3 y 5) + MPMS 11.1-2004 §11.1.7.2",
        (false, Base::F60) => "MPMS 11.1-2004 §11.1.6.2 (Tipo 2), sin HYC",
        (false, _) => "MPMS 11.1-2004 §11.1.7.2 (Tipo 2M), sin HYC",
    };
    rsx! {
        section { class: "card results",
            h2 { "Resultado a condiciones base" }
            div { class: "big",
                span { class: "value", "{form::fmt_api(r.api60)}" }
                span { class: "unit-label", " °API" }
            }
            dl {
                dt { "Temperatura usada (corregida y promediada)" } dd { "{r.t_used:.2} {form::base_temp_unit(r.base)}" }
                dt { "Densidad relativa 60/60 °F" } dd { "{form::fmt_dr(r.dr60)}" }
                dt { "Densidad a 15 °C" } dd { "{form::fmt_kgm3(r.rho15)} kg/m³" }
                dt { "Densidad a 20 °C" } dd { "{form::fmt_kgm3(r.rho20)} kg/m³" }
                dt { "Densidad a 60 °F" } dd { "{form::fmt_kgm3(r.rho60)} kg/m³" }
                dt { "VCF observado → {r.base.label()}" } dd { "{form::fmt_factor(r.vcf_observed_rounded)}" }
                dt { "Subgrupo MPMS 11.1" } dd { "{r.subgroup.label()}" }
            }
            if let Some(d) = r.t_spread_c.filter(|d| *d > T_SPREAD_LIMIT_C + 1e-9) {
                p { class: "warn",
                    "La temperatura inicial y la final difieren {d:.2} °C, más de 0.05 °C: D1298 §9 pide repetir la medición hasta que sea estable."
                }
            }
            if !r.converged {
                p { class: "warn", "La iteración de §11.1.6.2 no convergió en 15 pasos: revisa los datos." }
            }
            p { class: "cite", "Cálculo: {route}. Redondeo de reporte: 0.1 °API, 0.0001 DR, 0.1 kg/m³ (D1298 §11)." }
            if let Some(s) = &r.d1298 {
                details {
                    summary { "Pasos de D1298 §10 (sin redondear)" }
                    dl { class: "steps",
                        dt { "Lectura corregida" } dd { "{form::fmt_raw(s.corrected_reading)}" }
                        dt { "Paso 1: kg/m³ (Ec. 2 o 3)" } dd { "{form::fmt_raw(s.step1_kgm3)}" }
                        dt { "Paso 2: HYC (Ec. 4, 5 o 6)" } dd { "{form::fmt_raw(s.step2_hyc)}" }
                        dt { "Paso 3: kg/m³ × HYC (Ec. 7)" } dd { "{form::fmt_raw(s.step3_kgm3_hyc)}" }
                        if let Some(v) = s.step4a_dr {
                            dt { "Paso 4a: DR a MPMS 11.1 (Ec. 8)" } dd { "{form::fmt_raw(v)}" }
                        }
                        if let Some(v) = s.step4b_dr60 {
                            dt { "Paso 4b: DR 60/60 °F" } dd { "{form::fmt_raw(v)}" }
                        }
                        if let Some(v) = s.step4c_api60 {
                            dt { "Paso 4c: °API (Ec. 9)" } dd { "{form::fmt_raw(v)}" }
                        }
                        if let Some(v) = s.step5_kgm3_base {
                            dt { "Paso 5: kg/m³ a la base" } dd { "{form::fmt_raw(v)}" }
                        }
                    }
                }
            }
        }
    }
}

/// Sección 2: VCF para llevar un volumen medido a t y P a la base.
#[component]
fn VcfSection(vcf: Signal<VcfForm>, rho60: f64, group: Group) -> Element {
    let f = vcf.read().clone();
    let res = f.compute(rho60, group);
    let base = form::base_from_key(&f.base);
    let cite = match base {
        Base::F60 => "MPMS 11.1-2004 §11.1.6.1 (Tipo 1)",
        _ => "MPMS 11.1-2004 §11.1.7.1 (Tipo 1M)",
    };
    rsx! {
        section { class: "card",
            h2 { "2. Corrección de volumen (VCF)" }
            p { class: "hint", "Con la densidad del resultado anterior, para un volumen medido a otra temperatura y presión." }
            div { class: "row",
                label { "Temperatura del líquido"
                    div { class: "unit",
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            value: "{f.t}",
                            oninput: move |e| vcf.write().t = e.value(),
                        }
                        select {
                            value: "{f.t_unit}",
                            onchange: move |e| vcf.write().t_unit = e.value(),
                            option { value: "C", selected: f.t_unit == "C", "°C" }
                            option { value: "F", selected: f.t_unit == "F", "°F" }
                        }
                    }
                }
                label { "Presión manométrica"
                    div { class: "unit",
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            value: "{f.p}",
                            oninput: move |e| vcf.write().p = e.value(),
                        }
                        select {
                            value: "{f.p_unit}",
                            onchange: move |e| vcf.write().p_unit = e.value(),
                            option { value: "kpa", selected: f.p_unit == "kpa", "kPa" }
                            option { value: "psig", selected: f.p_unit == "psig", "psig" }
                            option { value: "bar", selected: f.p_unit == "bar", "bar" }
                        }
                    }
                }
            }
            label { "Llevar a la base"
                select {
                    value: "{f.base}",
                    onchange: move |e| vcf.write().base = e.value(),
                    option { value: "15C", selected: f.base == "15C", "15 °C" }
                    option { value: "60F", selected: f.base == "60F", "60 °F" }
                    option { value: "20C", selected: f.base == "20C", "20 °C" }
                }
            }
            if f.t.trim().is_empty() {
                p { class: "hint", "Ingresa la temperatura del líquido para ver los factores." }
            } else {
            match res {
                Ok(v) => rsx! {
                    dl { class: "factors",
                        dt { "CTL" } dd { "{form::fmt_factor(v.ctl)}" }
                        dt { "CPL" } dd { "{form::fmt_factor(v.cpl)}" }
                        dt { "CTPL (VCF)" } dd { class: "strong", "{form::fmt_factor(v.ctpl_rounded)}" }
                    }
                    p { class: "cite", "Cálculo: {cite}, subgrupo {v.subgroup.label()}. Solo el CTPL se redondea a 5 decimales (§11.1.5.4); CTL y CPL se muestran a 5 decimales como referencia." }
                },
                Err(e) => rsx! { p { class: "error", role: "alert", "{e}" } },
            }
            }
        }
    }
}

/// Pantalla de carga de la app móvil: logo y nombre, y se desvanece sola
/// (animación CSS `splash-out`, sin temporizadores).
#[component]
fn Splash() -> Element {
    rsx! {
        div { class: "splash", aria_hidden: "true",
            div { class: "splash-logo", dangerous_inner_html: LOGO_SVG }
            p { class: "splash-title", "Calculadora API" }
            p { class: "splash-sub", "ASTM D1298 · API MPMS 11.1" }
            div { class: "splash-bar", div {} }
        }
    }
}

#[component]
fn Notes() -> Element {
    rsx! {
        footer { class: "notes",
            p { "Supuestos: la lectura de hidrómetro se toma a presión atmosférica (D1298 §10). Las temperaturas en °C se pasan a °F (°F = 1.8·°C + 32) cuando la escala es °API o DR 60/60 °F." }
            p { "Fuera de alcance: GLP y LGN (MPMS 11.2.4) y los tipos 3 y 3M de MPMS 11.1. Los rangos de MPMS 11.1 son −50 a 150 °C, 0 a 1500 psig y −10 a 100 °API (crudo)." }
            p { "Black Dog Solutions · v{VERSION}" }
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn splash_shows_logo_and_name() {
        let mut dom = VirtualDom::new(Splash);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("class=\"splash\""));
        assert!(html.contains("Logo API Gravity"));
        assert!(html.contains("Calculadora API"));
    }
    use super::*;

    /// Renderiza la app en HTML sin navegador y revisa que salga el ejemplo 1 de D1298.
    #[test]
    fn renders_default_example() {
        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        if std::env::var("DUMP_HTML").is_ok() {
            println!("{html}");
        }
        assert!(html.contains("Calculadora API"));
        assert!(html.contains("32.0"), "falta 32.0 °API en:\n{html}");
        assert!(html.contains("0.8657"));
        assert!(html.contains("CTPL (VCF)"));
        assert!(html.contains("Certificado del termómetro"));
        assert!(html.contains("Temperatura usada"));
        assert!(html.contains("Logo API Gravity"), "falta el logo");
        assert!(html.contains("menisco y/o certificados"));
        let tipo = html.find("Tipo de lectura").expect("falta tipo");
        let grupo = html.find("Grupo de producto").expect("falta grupo");
        let lectura = html.find("g-read").expect("falta la cuadrícula");
        assert!(
            tipo < grupo && grupo < lectura,
            "orden: tipo, grupo, lectura"
        );
        let d1298 = html
            .find("ASTM D1298-24 (API MPMS 9.1)")
            .expect("falta D1298");
        let mpms = html.find("con API MPMS 11.1").expect("falta MPMS 11.1");
        assert!(d1298 < mpms, "D1298 debe ir antes que MPMS 11.1");
    }
}
