//! Calculadora de gravedad API (Black Dog Solutions).
//!
//! Interfaz en Dioxus 0.7 para web (WASM) y Android, sobre el núcleo `api_core`
//! (ASTM D1298-24 §10, con el paso a base de API MPMS 11.1-2004).

mod blending;
mod conv;
mod evap;
mod fluids;
mod form;
mod gas;
mod htg;
mod i18n;
mod marine;
mod master;
mod meter;
mod modules;
mod nearby;
mod news;
mod orifice;
mod prover;
mod prover_gm;
mod puente;
mod recon;
mod share;
mod stats;
mod steps;
mod store;
mod strapping;
mod tank;
mod truck;

use api_core::Group;
use api_core::calculator::{BaseDensities, ReadingKind, T_SPREAD_LIMIT_C};
use api_core::d1298::Base;
use dioxus::prelude::*;
use form::{FromResult, ObservedForm, Screen, VcfForm};
use i18n::{Lang, n};

/// Estilos en línea: llegan con el primer dibujo de la pantalla, sin esperar a cargar un
/// archivo aparte (así no se ve un instante la página sin estilos, con el logo enorme).
const MAIN_CSS: &str = include_str!("../assets/main.css");
/// Logo del encabezado. Para cambiarlo, reemplaza `app/assets/logo.svg`
/// por el logo en SVG con el mismo nombre. Va en línea para que funcione
/// igual en web, en Android y en la página publicada.
const LOGO_SVG: &str = include_str!("../assets/logo.svg");
/// Ícono de ayuda (signo de pregunta en un círculo), trazo de 2 px en el color del texto.
const HELP_ICON: &str = r#"<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.1 9a3 3 0 0 1 5.8 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#;
/// Página del autor (la dio Willy Corzo).
const AUTHOR_URL: &str = "https://www.willycorzo.com/";
/// Flecha de enlace externo, mismo trazo que los demás íconos.
const EXTERNAL_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6"/><path d="M20 4l-9 9"/><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/></svg>"#;
/// Chevron de las secciones desplegables; gira al abrirse.
const CHEVRON_ICON: &str = r#"<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>"#;
/// Flecha para volver, mismo trazo que el ícono de ayuda.
const BACK_ICON: &str = r#"<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 12H5"/><path d="M12 19l-7-7 7-7"/></svg>"#;
/// Íconos de la barra de navegación, mismo trazo que los demás.
const API_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3s6 6.5 6 11a6 6 0 0 1-12 0c0-4.5 6-11 6-11z"/></svg>"#;
const VCF_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 14.8V5a2 2 0 0 0-4 0v9.8a4 4 0 1 0 4 0z"/><path d="M12 9v7"/></svg>"#;
/// Ícono de Conversiones: flechas en ambos sentidos.
const CONV_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8h14"/><path d="M15 5l3 3-3 3"/><path d="M20 16H6"/><path d="M9 13l-3 3 3 3"/></svg>"#;
/// Ícono de Tanque: un tanque vertical con su nivel.
const TANK_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="5" rx="7" ry="2.5"/><path d="M5 5v14c0 1.4 3.1 2.5 7 2.5s7-1.1 7-2.5V5"/><path d="M5 13c0 1.4 3.1 2.5 7 2.5s7-1.1 7-2.5"/></svg>"#;
const FLUIDS_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 3h6"/><path d="M10 3v6.5L4.6 18.2A1.8 1.8 0 0 0 6.1 21h11.8a1.8 1.8 0 0 0 1.5-2.8L14 9.5V3"/><path d="M7.5 15h9"/></svg>"#;
const METER_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12h3"/><path d="M19 12h3"/><rect x="5" y="7" width="14" height="10" rx="2"/><path d="M9 12h2l1-2 1 4 1-2h1"/></svg>"#;
const PROVER_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 9h14a4 4 0 0 1 0 8H3"/><path d="M3 5v16"/><path d="M8 13h6"/></svg>"#;
const MARINE_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 15h18l-2 4H5z"/><path d="M6 15V9h8l3 6"/><path d="M9 9V5"/><path d="M2 21c2 0 2-1 4-1s2 1 4 1 2-1 4-1 2 1 4 1 2-1 4-1"/></svg>"#;
const STATS_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v18h18"/><path d="M7 14l4-4 3 3 5-6"/><path d="M7 7h12" stroke-dasharray="2 2"/></svg>"#;
const STRAPPING_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5v13c0 1.7 3.1 3 7 3s7-1.3 7-3V5"/><ellipse cx="12" cy="5" rx="7" ry="2.5"/><path d="M2 12c0 2 4.5 3.5 10 3.5S22 14 22 12"/><path d="M8 14.9v2"/><path d="M12 15.5v2"/><path d="M16 14.9v2"/></svg>"#;
const RECON_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v16"/><path d="M7 20h10"/><path d="M5 7h14"/><path d="M5 7l-3 6h6z"/><path d="M19 7l-3 6h6z"/></svg>"#;
const HTG_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5v13c0 1.7 3.1 3 7 3s7-1.3 7-3V5"/><ellipse cx="12" cy="5" rx="7" ry="2.5"/><path d="M5 12h7"/><path d="M12 12v5"/><path d="M10 15l2 2 2-2"/></svg>"#;
const TRUCK_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 7h12v9H2z"/><path d="M14 10h4l4 3.5V16h-8"/><circle cx="6.5" cy="18" r="2"/><circle cx="17.5" cy="18" r="2"/></svg>"#;
const EVAP_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 11v7c0 1.7 3.6 3 8 3s8-1.3 8-3v-7"/><path d="M4 11l8-3 8 3"/><path d="M8 5c0-1.5 1.5-1.5 1.5-3"/><path d="M12 5c0-1.5 1.5-1.5 1.5-3"/><path d="M16 5c0-1.5 1.5-1.5 1.5-3"/></svg>"#;
const ORIFICE_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M3 18h18"/><path d="M12 6v3.5"/><path d="M12 14.5V18"/><path d="M4 12h13"/><path d="M14.5 9.5L17 12l-2.5 2.5"/></svg>"#;
const GAS_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3c1 3.5 5.5 5.5 5.5 10.5a5.5 5.5 0 0 1-11 0c0-2 .8-3.3 1.8-4.5.4 1.3 1 2 1.9 2.5C10 8.5 10.5 5.5 12 3z"/></svg>"#;
const MASTER_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="5"/><path d="M8 8l2-2"/><path d="M13 8h4a4 4 0 0 1 4 4v5H3"/><path d="M6 21l-3-4 3-3"/></svg>"#;
const HOME_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5"/></svg>"#;
const LINE_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12h4"/><path d="M17 12h4"/><circle cx="12" cy="12" r="5"/><path d="M12 12l2.5-2.5"/></svg>"#;
/// Íconos del tema: pantalla (según el dispositivo), sol (claro) y luna (oscuro).
const THEME_SYSTEM_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8"/><path d="M12 16v4"/></svg>"#;
const THEME_LIGHT_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>"#;
const THEME_DARK_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/></svg>"#;

/// Opciones del tema: clave, ícono y nombre en el idioma.
fn theme_options(t: &i18n::Tr) -> [(&'static str, &'static str, &'static str); 3] {
    [
        ("system", THEME_SYSTEM_ICON, t.theme_system),
        ("light", THEME_LIGHT_ICON, t.theme_light),
        ("dark", THEME_DARK_ICON, t.theme_dark),
    ]
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `?pasos=1` abre «Pasos del cálculo» de entrada (para capturas y enlaces de estudio).
static OPEN_STEPS: GlobalSignal<bool> = Signal::global(|| false);
/// Pone el tema en <html> (data-theme) y lo guarda. "system" quita el atributo y deja que
/// mande el modo del equipo.
fn apply_theme(theme: &str, save: bool) {
    puente::apply_theme(theme, save);
}

/// Cambia el idioma y lo guarda.
fn set_lang(mut lang: Signal<Lang>, tag: &str) {
    let new = Lang::from_tag(tag);
    lang.set(new);
    puente::save_lang(new.key());
}

/// Cambia el tema (system, light o dark) y lo guarda.
fn set_theme(mut theme: Signal<String>, key: &str) {
    let key = match key {
        "light" | "dark" => key,
        _ => "system",
    };
    theme.set(key.to_string());
    apply_theme(key, true);
}

/// Idioma y tema a la vista en el encabezado. Solo se muestra en computador (puntero fino y
/// pantalla ancha, ver la hoja de estilos); en el teléfono siguen dentro de Ayuda.
#[component]
fn DeskPrefs(lang: Signal<Lang>, theme: Signal<String>) -> Element {
    let l = lang();
    let t = l.tr();
    let current = theme();
    rsx! {
        div { class: "desk-prefs",
            select {
                class: "pref",
                aria_label: "{t.language}",
                title: "{t.language}",
                value: "{l.key()}",
                onchange: move |e| set_lang(lang, &e.value()),
                for x in Lang::ALL {
                    option { value: x.key(), selected: x == l, "{x.name()}" }
                }
            }
            // Tema con íconos; el activo lleva borde y fondo (no solo color) y aria-pressed.
            div { class: "theme-icons", role: "group", aria_label: "{t.theme}",
                for (key , icon , label) in theme_options(t) {
                    button {
                        r#type: "button",
                        class: if current == key { "theme-icon on" } else { "theme-icon" },
                        aria_pressed: current == key,
                        aria_label: "{label}",
                        title: "{label}",
                        onclick: move |_| set_theme(theme, key),
                        span { aria_hidden: "true", dangerous_inner_html: icon }
                    }
                }
            }
        }
    }
}

fn main() {
    // En la web, Dioxus usa por omisión `WebHistory`, que al arrancar reemplaza el estado del
    // historial por la posición de desplazamiento y borra la pantalla que guardamos ahí: al
    // recargar, la app volvía a Gravedad API. La app no usa el enrutador, así que basta con un
    // historial en memoria para Dioxus; el del navegador lo maneja la app (`go_to`).
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    {
        let cfg = dioxus::web::Config::new()
            .history(std::rc::Rc::new(dioxus::history::MemoryHistory::default()));
        dioxus::LaunchBuilder::new().with_cfg(cfg).launch(App);
    }
    #[cfg(not(all(feature = "web", target_arch = "wasm32")))]
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    let mut obs = use_signal(ObservedForm::default);
    let mut vcf = use_signal(VcfForm::default);
    // En el teléfono la app abre en el inicio; en pantalla ancha el inicio se ve como
    // Gravedad API con las pestañas (lo decide el CSS, sin parpadeo).
    let mut screen = use_signal(|| Screen::Home);
    let mut line = use_signal(form::LineForm::default);
    let mut conv = use_signal(conv::ConvForm::default);
    let mut tank = use_signal(tank::TankForm::default);
    let mut fluids = use_signal(fluids::FluidsForm::default);
    let mut meter = use_signal(meter::MeterForm::default);
    // Las pantallas descritas por datos, por la clave de cada una.
    let mut mods = use_signal(std::collections::BTreeMap::<String, modules::ModForm>::new);
    // Datos que trae la dirección: `?tipo=…&valor=…` llena Gravedad API y
    // `?pantalla=vcf&d15=…&t=…` abre la pantalla VCF con sus datos.
    let mut link_problems = use_signal(Vec::<&'static str>::new);
    // Lo escrito se guarda en `sessionStorage` (ver `store`) y vuelve al recargar. No se guarda
    // nada hasta haber leído lo anterior, para no pisarlo con los valores iniciales.
    let mut restored = use_signal(|| false);
    use_effect(move || {
        let json = store::dump(&store::Forms {
            api: &obs.read(),
            vcf: &vcf.read(),
            line: &line.read(),
            conv: &conv.read(),
            tank: &tank.read(),
            fluids: &fluids.read(),
            meter: &meter.read(),
            modules: &mods.read(),
        });
        if restored() {
            puente::store_write(store::KEY, &json);
        }
    });
    use_future(move || async move {
        let saved = puente::store_read(store::KEY).await;
        let s = store::load(&saved);
        if let Some(f) = s.api {
            obs.set(f);
        }
        if let Some(f) = s.vcf {
            vcf.set(f);
        }
        if let Some(f) = s.line {
            line.set(f);
        }
        if let Some(f) = s.conv {
            conv.set(f);
        }
        if let Some(f) = s.tank {
            tank.set(f);
        }
        if let Some(f) = s.fluids {
            fluids.set(f);
        }
        if let Some(f) = s.meter {
            meter.set(f);
        }
        if let Some(f) = s.modules {
            mods.set(f);
        }
        restored.set(true);
        // Los datos de un enlace mandan sobre lo guardado.
        let q = puente::search().await;
        match form::screen_from_query(&q) {
            Ok(Some(Screen::Line)) => {
                let d = form::line_from_query(&q);
                line.set(d.form);
                link_problems.set(d.problems);
                open_linked(screen, Screen::Line).await;
            }
            Ok(Some(Screen::Conv)) => {
                let (f, problems) = conv::conv_from_query(&q);
                conv.set(f);
                link_problems.set(problems);
                open_linked(screen, Screen::Conv).await;
            }
            Ok(Some(Screen::Tank)) => {
                let (f, problems) = tank::tank_from_query(&q);
                tank.set(f);
                link_problems.set(problems);
                open_linked(screen, Screen::Tank).await;
            }
            Ok(Some(Screen::Fluids)) => {
                let (f, problems) = fluids::fluids_from_query(&q);
                fluids.set(f);
                link_problems.set(problems);
                open_linked(screen, Screen::Fluids).await;
            }
            Ok(Some(Screen::Meter)) => {
                let (f, problems) = meter::meter_from_query(&q);
                meter.set(f);
                link_problems.set(problems);
                open_linked(screen, Screen::Meter).await;
            }
            Ok(Some(s)) if modules::spec(s).is_some() => {
                let spec = modules::spec(s).unwrap_or(&prover::SPEC);
                let (f, problems) = spec.parse_query(&q);
                mods.write().insert(s.key().to_string(), f);
                link_problems.set(problems);
                open_linked(screen, s).await;
            }
            Ok(Some(Screen::Vcf)) => {
                let d = form::vcf_from_query(&q);
                vcf.set(d.form);
                link_problems.set(d.problems);
                open_linked(screen, Screen::Vcf).await;
            }
            other => {
                let mut problems = if other.is_err() {
                    vec!["pantalla"]
                } else {
                    Vec::new()
                };
                let filled = form::from_query(&q);
                let linked = filled.is_some();
                if let Some(d) = filled {
                    obs.set(d.form);
                    problems.extend(d.problems);
                }
                link_problems.set(problems);
                if linked {
                    open_linked(screen, Screen::Api).await;
                } else {
                    // Al recargar, el navegador conserva el estado del historial: si ya
                    // había una calculadora abierta, se vuelve a ella sin tocar el historial,
                    // para que Atrás siga llevando al inicio.
                    let state = puente::history_state().await;
                    match form::screen_from_history(&state) {
                        Some(s) if s.active_on(android()) => screen.set(s),
                        _ => puente::replace_home(),
                    }
                }
            }
        }
    });
    let incomplete = obs.read().is_incomplete();
    let result = obs.read().compute();
    let group = form::group_from_key(&obs.read().group);
    let from_result = match (&result, incomplete) {
        (Ok(r), false) => Some(FromResult {
            reading: form::kind_from_key(&obs.read().kind),
            r: r.clone(),
            group,
        }),
        _ => None,
    };
    let mut lang = use_signal(|| Lang::Es);
    let mut help_open = use_signal(|| false);
    let mut theme = use_signal(|| "system".to_string());
    // `?ayuda=1` abre la pantalla de ayuda; `?pasos=1`, los pasos del cálculo, y `?tabla=1`,
    // la tabla corta de VCF (para capturas y para enlazarlos).
    use_future(move || async move {
        let q = puente::search().await;
        if q.trim_start_matches('?').split('&').any(|p| p == "ayuda=1") {
            // Con un enlace a otra calculadora, «Volver» lleva a ella (no a Gravedad API): la
            // pantalla se toma del enlace, que puede no haberse aplicado todavía.
            let linked = q
                .trim_start_matches('?')
                .split('&')
                .find_map(|p| p.strip_prefix("pantalla="))
                .and_then(Screen::from_key)
                .filter(|s| s.active_on(android()));
            // Se espera a que el enlace abra su pantalla, para que la ayuda quede encima de ella
            // en el historial.
            if let Some(to) = linked {
                for _ in 0..20 {
                    if *screen.peek() == to {
                        break;
                    }
                    puente::sleep(100).await;
                }
            }
            open_help(help_open, linked.unwrap_or(screen()));
        } else if q.trim_start_matches('?').is_empty() {
            // Recarga con la ayuda abierta: su entrada sigue en el historial.
            let state = puente::history_state().await;
            if state.starts_with("1|") {
                help_open.set(true);
            }
        }
        if q.trim_start_matches('?').split('&').any(|p| p == "pasos=1") {
            *OPEN_STEPS.write() = true;
        }
        if q.trim_start_matches('?').split('&').any(|p| p == "tabla=1") {
            *nearby::OPEN_NEARBY.write() = true;
        }
    });
    // La barra fija aparece solo cuando la cifra del resultado no se ve en pantalla y no
    // hay un campo con el teclado abierto.
    let mut result_hidden = use_signal(|| false);
    // Barra del resultado abierta (también muestra la DR 60/60 °F).
    let mut bar_open = use_signal(|| false);
    use_future(move || async move {
        puente::watch_result(move |hidden| result_hidden.set(hidden)).await;
    });
    use_future(move || async move {
        puente::live_summary();
    });
    // Tema guardado (claro, oscuro o según el dispositivo).
    use_future(move || async move {
        let t = puente::get_theme().await;
        if !t.is_empty() {
            let t = match t.as_str() {
                "light" | "dark" => t,
                _ => "system".to_string(),
            };
            apply_theme(&t, false);
            theme.set(t);
        }
    });
    // La pantalla de ayuda se cierra con «Volver», con el botón Atrás de Android o del
    // navegador: todas pasan por el historial, que avisa con popstate.
    use_future(move || async move {
        puente::listen_back(move |state| {
            let (help, key) = state.split_once('|').unwrap_or(("0", "api"));
            let was_open = *help_open.peek();
            help_open.set(help == "1");
            screen.set(
                Screen::from_key(key)
                    .filter(|s| s.active_on(android()))
                    .unwrap_or(Screen::Home),
            );
            if was_open && help != "1" {
                puente::focus_help_btn();
            } else if !was_open {
                puente::screen_top();
            }
        })
        .await;
    });
    // Al abrir: idioma guardado o el del equipo. No corre en las pruebas sin navegador.
    use_future(move || async move {
        let tag = puente::get_lang().await;
        if !tag.is_empty() {
            lang.set(Lang::from_tag(&tag));
        }
    });
    let l = lang();
    let t = l.tr();
    // Parámetros del enlace que no se pudieron usar; sin-vidrio=1 tiene su propio aviso.
    let other_problems = link_problems
        .read()
        .iter()
        .filter(|p| **p != "sin-vidrio")
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    // El valor de ejemplo se muestra con el separador decimal del idioma.
    let mut obs_w = obs;
    use_effect(move || {
        let l = lang();
        let v = obs_w.peek().value.clone();
        if v == "33.2" || v == "33,2" {
            obs_w.write().value = n(l, "33.2");
        }
    });
    // Marca el idioma del documento (lectores de pantalla y traducción del navegador).
    use_effect(move || {
        puente::set_doc_lang(lang().key());
    });

    // Gravedad API. En pantalla ancha también es lo que se ve en el inicio.
    let api_view = rsx! {
            div { class: "cols",
                div { class: "col",
                    ObservedSection { obs, lang: l }
                }
                div { class: "col res",
                    if incomplete {
                        section { class: "card results empty",
                            h2 { "{t.results_title}" }
                            p { class: "hint", "{t.empty_hint}" }
                        }
                    } else {
                        match &result {
                            Ok(r) => rsx! {
                                BaseResults {
                                    r: r.clone(),
                                    lang: l,
                                    table: form::table_api(form::kind_from_key(&obs.read().kind), group),
                                    group,
                                    inputs: observed_inputs(l, &obs.read()),
                                    read_unit: read_unit(l, form::kind_from_key(&obs.read().kind)),
                                    on_send: move |_| {
                                        let mut w = vcf.write();
                                        w.linked = true;
                                        w.base_manual = false;
                                        drop(w);
                                        go_to(screen, Screen::Vcf);
                                    },
                                }
                            },
                            Err(e) => rsx! {
                                section { class: "card error", id: "error-api", "{i18n::error_text(l, e)}" }
                            },
                        }
                    }
                }
            }
    };
    let at_home = screen() == Screen::Home;
    let shows_api = matches!(screen(), Screen::Api | Screen::Home);

    // Título de la pestaña según la calculadora abierta (lectores de pantalla e historial). Va
    // por el puente: el componente Title de Dioxus usa eval, que la política de contenido no deja.
    use_effect(move || {
        let t = lang().tr();
        let s = screen();
        let title = if s == Screen::Home || help_open() {
            t.page_title.to_string()
        } else {
            format!("{} · {}", screen_name(t, s), t.page_title)
        };
        puente::set_title(&title);
    });
    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        document::Style { "{MAIN_CSS}" }
        // Marca la app de Android para que el CSS reserve la barra de estado.
        if cfg!(feature = "mobile") {
            div { class: "android-marker", hidden: true }
        }
        if help_open() {
            HelpScreen { lang, theme }
        }
        main { class: if at_home { "app at-home" } else { "app" }, hidden: help_open(),
            p { id: "resumen-vivo", class: "sr-only", role: "status", aria_live: "polite", aria_atomic: "true" }
            if let (true, false, true, Ok(r)) = (shows_api, incomplete, result_hidden(), &result) {
                div { class: "result-bar",
                    div { class: "rb-main",
                        button {
                            r#type: "button",
                            class: "rb-go",
                            aria_label: "{t.see_result}: {n(l, form::fmt_api(r.api60))} °API {t.at_word} 60 °F",
                            onclick: move |_| {
                                puente::go_result();
                            },
                            span { class: "rb-text",
                                span { class: "rb-label", "{t.result_bar}" }
                                span { class: "rb-value", "{n(l, form::fmt_api(r.api60))}" span { class: "rb-unit", " °API @ 60 °F" } }
                            }
                        }
                        // Abierta: además del °API, la densidad relativa 60/60 °F, la misma del
                        // resultado (ρ60 / 999,016 kg/m³; D1298-24 §10.4, paso 4b).
                        div { id: "barra-mas", class: "rb-more", hidden: !bar_open(),
                            span { class: "rb-more-label", "{t.dr60}" }
                            span { class: "rb-more-value", "{n(l, form::fmt_dr(r.dr60))}" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "rb-toggle",
                        aria_expanded: bar_open(),
                        aria_controls: "barra-mas",
                        aria_label: if bar_open() { t.bar_less } else { t.bar_more },
                        title: if bar_open() { t.bar_less } else { t.bar_more },
                        onclick: move |_| bar_open.toggle(),
                        span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                    }
                }
            }
            header { class: "top",
                div { class: "logo", dangerous_inner_html: LOGO_SVG }
                div { class: "titles",
                    h1 { "{t.title}" }
                    // Norma de la calculadora abierta. En el inicio del teléfono, una línea
                    // general; en pantalla ancha el inicio es Gravedad API (lo decide el CSS).
                    if at_home {
                        p { class: "sub sub-home", "{t.header_home}" }
                    }
                    p { class: if at_home { "sub sub-api" } else { "sub" }, "{screen_norm(t, screen())}" }
                }
                DeskPrefs { lang, theme }
                button {
                    r#type: "button",
                    class: "help-btn",
                    aria_label: "{t.help}",
                    title: "{t.help}",
                    onclick: move |_| open_help(help_open, screen()),
                    span { aria_hidden: "true", dangerous_inner_html: HELP_ICON }
                }
            }
            if !link_problems.read().is_empty() {
                div { class: "warn link-warn", role: "alert",
                    p {
                        if link_problems.read().contains(&"sin-vidrio") {
                            "{t.glass_only} "
                        }
                        if !other_problems.is_empty() {
                            "{t.link_problem}: {other_problems}."
                        }
                    }
                    // El aviso se cierra al corregir el dato o con este botón.
                    button {
                        r#type: "button",
                        class: "link-btn warn-close",
                        onclick: move |_| link_problems.write().clear(),
                        "{t.close_notice}"
                    }
                }
            }
            NavBar { screen, lang: l }
            if !at_home {
                PhoneBar { screen, lang: l }
            }
            match screen() {
                Screen::Home => rsx! {
                    HomeScreen { screen, lang: l }
                    div { class: "home-api", {api_view} }
                },
                Screen::Api => api_view,
                Screen::Vcf => rsx! { VcfScreen { vcf, from_result, lang: l } },
                Screen::Line => rsx! { LineScreen { line, lang: l } },
                Screen::Conv => rsx! { ConvScreen { conv, lang: l } },
                Screen::Tank => rsx! { TankScreen { tank, lang: l } },
                Screen::Fluids => rsx! { FluidsScreen { fluids, lang: l } },
                Screen::Meter => rsx! { MeterScreen { meter, lang: l } },
                s => rsx! { ModuleScreen { mods, screen: s, lang: l } },
            }
        }
    }
}

/// Abre la pantalla que pide el enlace. En el teléfono queda encima del inicio, para que
/// Atrás vuelva a él; en pantalla ancha reemplaza la entrada del historial, como antes.
async fn open_linked(mut screen: Signal<Screen>, to: Screen) {
    if !to.active_on(android()) {
        return;
    }
    screen.set(to);
    // La dirección queda sin los datos del enlace (solo `ayuda=1`, `pasos=1` y `tabla=1`): así, al
    // recargar, vuelve lo que se escribió después y no el dato del enlace (decisión del 23 dic).
    puente::open_linked(to.key(), puente::narrow().await);
}

/// Sección 1: datos de la lectura observada.
#[component]
fn ObservedSection(obs: Signal<ObservedForm>, lang: Lang) -> Element {
    let t = lang.tr();
    let f = obs.read().clone();
    let kind = form::kind_from_key(&f.kind);
    // Campo con error (para aria-invalid y ligarlo al mensaje del resultado).
    let bad = if f.is_incomplete() {
        None
    } else {
        f.compute().err().and_then(|e| {
            form::invalid_field(&e, &[("value", &f.value), ("t", &f.t), ("t2", &f.t2)])
        })
    };
    let inv = |k: &str| if bad == Some(k) { "true" } else { "false" };
    let desc = |k: &str| if bad == Some(k) { "error-api" } else { "" };
    let unit_hint = match kind {
        ReadingKind::Api => "°API",
        ReadingKind::RelativeDensity => t.rd,
        ReadingKind::Density15 | ReadingKind::Density20 => "kg/m³",
    };
    // La DR de los hidrómetros es siempre 60/60 °F: se dice junto a la lectura.
    let read_hint = match kind {
        ReadingKind::RelativeDensity => format!("{} 60/60 °F", t.rd),
        _ => unit_hint.to_string(),
    };
    let t_hint = if f.t_unit == "C" { "°C" } else { "°F" };
    // Diferencia entre la temperatura inicial y la final, si pasa el límite de D1298 §9.
    let spread = f
        .compute()
        .ok()
        .and_then(|r| r.t_spread_c)
        .filter(|d| *d > T_SPREAD_LIMIT_C + 1e-9);
    // Correcciones con valor distinto de cero: se cuentan aunque la sección esté cerrada.
    let applied = [&f.meniscus, &f.cert, &f.therm]
        .iter()
        .filter(|v| form::parse_num(v).is_some_and(|x| x != 0.0))
        .count()
        + usize::from(f.takes_scale() && form::parse_num(&f.scale).is_some());
    rsx! {
        section { class: "card",
            h2 { id: "pantalla-titulo", tabindex: "-1", "{t.sec1}" }
            // Tipo de lectura y grupo en la misma fila cuando el texto cabe (lo decide el CSS).
            div { class: "pair",
                label { "{t.kind}"
                    select {
                        value: "{f.kind}",
                        onchange: move |e| obs.write().set_kind(&e.value()),
                        for k in ReadingKind::ALL {
                            option { value: form::kind_key(k), selected: k == kind, "{i18n::kind_label(lang, k)}" }
                        }
                    }
                }
                label { "{t.group}"
                    select {
                        value: "{f.group}",
                        onchange: move |e| obs.write().group = e.value(),
                        for g in Group::ALL {
                            option { value: form::group_key(g), selected: form::group_key(g) == f.group,
                                "{i18n::group_option(lang, g, Some(&form::table_api(kind, g)))}"
                            }
                        }
                    }
                }
            }
            // Cuadrícula: lectura (2 filas) | temperatura inicial y final | unidad (2 filas). En el
            // teléfono: la lectura a lo ancho y debajo las dos temperaturas con °F/°C al lado.
            div { class: "obs-grid",
                label { class: "g-read", "{t.reading} ({read_hint})"
                    input {
                        class: "big-input",
                        r#type: "text",
                        inputmode: "decimal",
                        value: "{f.value}",
                        aria_invalid: inv("value"),
                        aria_describedby: desc("value"),
                        oninput: move |e| obs.write().value = e.value(),
                    }
                }
                label { class: "g-t1", span { "{t.t_initial}" span { class: "t-unit", " ({t_hint})" } }
                    input {
                        r#type: "text",
                        value: "{f.t}",
                        aria_invalid: inv("t"),
                        aria_describedby: desc("t"),
                        oninput: move |e| obs.write().t = e.value(),
                    }
                }
                label { class: "g-t2", span { "{t.t_final}" span { class: "t-unit", " ({t_hint})" } }
                    input {
                        r#type: "text",
                        placeholder: "{t.same_as_initial}",
                        value: "{f.t2}",
                        aria_invalid: inv("t2"),
                        aria_describedby: desc("t2"),
                        oninput: move |e| obs.write().t2 = e.value(),
                    }
                }
                div { class: "g-unit", role: "group", aria_label: "{t.unit_aria}",
                    span { class: "g-unit-label", "{t.unit}" }
                    div { class: "g-unit-btns",
                        for (key , label) in [("F", "°F"), ("C", "°C")] {
                            button {
                                r#type: "button",
                                class: if f.t_unit == key { "unit-btn on" } else { "unit-btn" },
                                aria_pressed: f.t_unit == key,
                                onclick: move |_| obs.write().set_t_unit(key),
                                "{label}"
                            }
                        }
                    }
                }
            }
            // El aviso de temperaturas va justo debajo de ellas (D1298 §9); mientras se ve,
            // reemplaza la nota del promedio, que dice lo mismo de otra forma.
            match spread {
                Some(d) => rsx! { p { class: "warn temps-warn", role: "status", "{i18n::spread_warning(lang, d)}" } },
                // La nota del promedio solo cuando hay temperatura final.
                None if !f.t2.trim().is_empty() => rsx! { p { class: "hint", "{t.temps_hint}" } },
                None => rsx! {},
            }
            // ASTM D1298 es solo para hidrómetro de vidrio: aquí siempre se aplica HYC
            // (§10). El camino sin vidrio queda en el núcleo para la calculadora de
            // densímetro digital y de línea.
            details {
                summary {
                    span { class: "disc-text",
                        span { class: "disc-title", "{t.corrections}" }
                        if applied > 0 {
                            span { class: "disc-meta on", "{i18n::applied(lang, applied)}" }
                        } else {
                            span { class: "disc-meta", "{t.optional}" }
                        }
                    }
                    span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                }
                div { class: "row",
                    label { "{t.meniscus} ({unit_hint})"
                        input {
                            r#type: "text",
                            placeholder: "0",
                            value: "{f.meniscus}",
                            oninput: move |e| obs.write().meniscus = e.value(),
                        }
                    }
                    label { "{t.hyd_cert} ({unit_hint})"
                        input {
                            r#type: "text",
                            placeholder: "0",
                            value: "{f.cert}",
                            oninput: move |e| obs.write().cert = e.value(),
                        }
                    }
                    label { "{t.therm_cert} ({t_hint})"
                        input {
                            r#type: "text",
                            placeholder: "0",
                            value: "{f.therm}",
                            oninput: move |e| obs.write().therm = e.value(),
                        }
                    }
                }
                p { class: "hint", "{t.corr_hint}" }
                if f.takes_scale() {
                    label { "{t.scale_ref} (°C)"
                        input {
                            r#type: "text",
                            placeholder: if f.kind == "d20" { "20" } else { "15" },
                            value: "{f.scale}",
                            oninput: move |e| obs.write().scale = e.value(),
                        }
                    }
                    p { class: "hint", "{t.scale_hint}" }
                }
            }
            // Fuera del desplegable, para que se vean aunque esté cerrado (por ejemplo, desde un
            // enlace). No detienen el cálculo.
            if f.unusual_meniscus() {
                p { class: "warn", role: "status", "{i18n::meniscus_warning(lang, kind)}" }
            }
            if let Some(x) = f.unusual_scale() {
                p { class: "warn", role: "status", "{i18n::scale_warning(lang, x)}" }
            }
            FormTools {
                lang,
                query: f.to_query(),
                clear_query: f.cleared().to_query(),
                on_clear: move |_| {
                    let c = obs.read().cleared();
                    obs.set(c);
                },
            }
        }
    }
}

/// Unidad de la lectura de Gravedad API.
fn read_unit(lang: Lang, k: ReadingKind) -> String {
    match k {
        ReadingKind::Api => "°API".into(),
        ReadingKind::RelativeDensity => format!("{} 60/60 °F", lang.tr().rd),
        ReadingKind::Density15 | ReadingKind::Density20 => "kg/m³".into(),
    }
}

/// Datos de Gravedad API para «Copiar pasos»: lectura, temperaturas, correcciones y grupo, con
/// sus unidades (antes la hoja copiada salía sin ellos).
fn observed_inputs(lang: Lang, f: &ObservedForm) -> Vec<(String, String)> {
    let t = lang.tr();
    let kind = form::kind_from_key(&f.kind);
    let tu = if f.t_unit == "C" { "°C" } else { "°F" };
    let mut v = vec![
        (t.kind.to_string(), i18n::kind_label(lang, kind).to_string()),
        (
            t.reading.to_string(),
            format!("{} {}", n(lang, f.value.trim()), read_unit(lang, kind)),
        ),
        (
            t.t_initial.to_string(),
            format!("{} {tu}", n(lang, f.t.trim())),
        ),
    ];
    if !f.t2.trim().is_empty() {
        v.push((
            t.t_final.to_string(),
            format!("{} {tu}", n(lang, f.t2.trim())),
        ));
    }
    for (label, val, unit) in [
        (t.meniscus, &f.meniscus, read_unit(lang, kind)),
        (t.hyd_cert, &f.cert, read_unit(lang, kind)),
        (t.therm_cert, &f.therm, tu.to_string()),
    ] {
        if !val.trim().is_empty() {
            v.push((label.to_string(), format!("{} {unit}", n(lang, val.trim()))));
        }
    }
    v.push((
        t.group.to_string(),
        i18n::group_label(lang, form::group_from_key(&f.group)).to_string(),
    ));
    v
}

/// Tarjeta de «Compartir» de Gravedad API: lectura y datos, °API a 60 °F en grande, DR, densidad
/// y VCF observado, y la norma con su tabla.
fn api_card(
    lang: Lang,
    r: &BaseDensities,
    inputs: &[(String, String)],
    route: &str,
    table: &str,
) -> share::Card {
    let t = lang.tr();
    let mut rows = vec![
        (t.dr60.to_string(), n(lang, form::fmt_dr(r.dr60))),
        (
            format!("{} 60 °F", t.density_at),
            format!("{} kg/m³", n(lang, form::fmt_kgm3(r.rho60))),
        ),
        (
            format!("{} 15 °C", t.density_at),
            format!("{} kg/m³", n(lang, form::fmt_kgm3(r.rho15))),
        ),
        (
            format!("{} {}", t.vcf_observed, r.base.label()),
            n(lang, form::fmt_factor(r.vcf_observed_rounded)),
        ),
    ];
    if r.base == Base::C20 {
        rows.insert(
            2,
            (
                format!("{} 20 °C", t.density_at),
                format!("{} kg/m³", n(lang, form::fmt_kgm3(r.rho20))),
            ),
        );
    }
    let cite = if table.is_empty() {
        route.to_string()
    } else {
        format!("{route} · {} {table}", t.table_word)
    };
    share::Card {
        lang: lang.code().to_string(),
        title: t.nav_api.to_string(),
        main_label: t.results_title.to_string(),
        main_value: n(lang, form::fmt_api(r.api60)),
        main_unit: "°API @ 60 °F".into(),
        rows,
        data_title: t.share_data.to_string(),
        inputs: inputs.to_vec(),
        cite,
        footer: format!("Black Dog Solutions · v{VERSION}"),
    }
}

/// Resultados a condiciones base.
#[component]
fn BaseResults(
    r: BaseDensities,
    lang: Lang,
    /// Tabla de MPMS 11.1-2004 del cálculo (p. ej. "5A").
    #[props(default)]
    table: String,
    /// Botón para llevar este resultado a la pantalla VCF.
    on_send: Option<EventHandler<()>>,
    /// Grupo del cálculo, para el aviso de zona ampliada.
    #[props(default = Group::Crude)]
    group: Group,
    /// Datos de entrada para «Copiar pasos» (lectura, temperaturas, correcciones y grupo).
    #[props(default)]
    inputs: Vec<(String, String)>,
    /// Unidad de la lectura (°API, DR 60/60 °F o kg/m³), para los pasos copiados.
    #[props(default)]
    read_unit: String,
) -> Element {
    let t = lang.tr();
    let t_used = n(lang, format!("{:.2}", r.t_used));
    let (steps, typ, no_hyc) = (t.steps_word, t.type_word, t.without_hyc);
    let table_note = match (table.is_empty(), r.d1298.is_some()) {
        (true, _) => String::new(),
        (false, true) => format!("{} {table}, {}. ", t.table_word, t.table_no_glass),
        (false, false) => format!("{} {table}. ", t.table_word),
    };
    let other_meta = match r.base {
        Base::C15 => "20 °C",
        Base::C20 => "15 °C",
        Base::F60 => "15 °C · 20 °C",
    };
    let route = match (r.d1298.is_some(), r.base) {
        (true, Base::F60) => format!("D1298-24 §10.4 ({steps} 1–4) + MPMS 11.1-2004 §11.1.6.2"),
        (true, _) => format!("D1298-24 §10.4 ({steps} 1–3, 5) + MPMS 11.1-2004 §11.1.7.2"),
        (false, Base::F60) => format!("MPMS 11.1-2004 §11.1.6.2 ({typ} 2), {no_hyc}"),
        (false, _) => format!("MPMS 11.1-2004 §11.1.7.2 ({typ} 2M), {no_hyc}"),
    };
    rsx! {
        section { class: "card results", id: "resultado", tabindex: "-1",
            h2 { "{t.results_title}" }
            div { class: "big-row",
                div { class: "big",
                    span { class: "value", "{n(lang, form::fmt_api(r.api60))}" }
                    span { class: "unit-label",
                        " °API "
                        span { aria_hidden: "true", "@" }
                        span { class: "sr-only", "{t.at_word}" }
                        " 60 °F"
                    }
                }
            }
            // A la vista: lo que es a 60 °F y, si la lectura es en kg/m³ a 15 o 20 °C, la
            // densidad a esa base. Las demás bases van en un desplegable.
            dl {
                dt { "{t.t_used}" } dd { "{t_used} {form::base_temp_unit(r.base)}" }
                dt { "{t.dr60}" } dd { "{n(lang, form::fmt_dr(r.dr60))}" }
                if r.base == Base::C15 {
                    dt { "{t.density_at} 15 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho15))} kg/m³" }
                }
                if r.base == Base::C20 {
                    dt { "{t.density_at} 20 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho20))} kg/m³" }
                }
                dt { "{t.density_at} 60 °F" } dd { "{n(lang, form::fmt_kgm3(r.rho60))} kg/m³" }
                dt { "{t.vcf_observed} {r.base.label()}" } dd { "{n(lang, form::fmt_factor(r.vcf_observed_rounded))}" }
                dt { "{t.subgroup_mpms}" } dd { "{i18n::subgroup_label(lang, r.subgroup)}" }
            }
            // Llevar el resultado al VCF: después de los datos del resultado, no junto a la cifra
            // principal, porque no es lo más importante de la tarjeta.
            // «Compartir» como imagen, solo en Android y en Gravedad API (con datos de entrada).
            if android() && !inputs.is_empty() {
                share::ShareButton { lang, card: api_card(lang, &r, &inputs, &route, &table) }
            }
            if let Some(send) = on_send {
                button {
                    r#type: "button",
                    class: "link-btn send-vcf",
                    onclick: move |_| send.call(()),
                    span { aria_hidden: "true", dangerous_inner_html: VCF_ICON }
                    "{t.send_to_vcf}"
                }
            }
            details { class: "other-densities",
                summary {
                    span { class: "disc-text",
                        span { class: "disc-title", "{t.other_densities}" }
                        span { class: "disc-meta", "{other_meta}" }
                    }
                    span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                }
                dl {
                    if r.base != Base::C15 {
                        dt { "{t.density_at} 15 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho15))} kg/m³" }
                    }
                    if r.base != Base::C20 {
                        dt { "{t.density_at} 20 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho20))} kg/m³" }
                    }
                }
            }
            ZoneWarnings {
                lang,
                group,
                rho60: r.rho60,
                t_f: if r.base == Base::F60 { r.t_used } else { api_core::mpms11_1::c_to_f(r.t_used) },
                p_psig: 0.0,
            }
            if !r.converged {
                p { class: "warn", "{i18n::not_converged(lang, group, r.rho60)}" }
            }
            // A la vista, la cita corta; la nota de la tabla y el redondeo van en los pasos.
            p { class: "cite",
                "{t.calc}: {route}"
                if !table.is_empty() {
                    " · {t.table_word} {table}"
                }
            }
            if let Some(s) = &r.d1298 {
                details { open: OPEN_STEPS(),
                    summary {
                        span { class: "disc-text",
                            span { class: "disc-title", "{t.steps_summary}" }
                            span { class: "disc-meta", "{t.steps_meta}" }
                        }
                        span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                    }
                    p { class: "cite", "{table_note}{t.report_rounding}" }
                    dl { class: "steps",
                        dt { "{t.corrected_reading}" } dd { "{n(lang, form::fmt_raw(s.corrected_reading))}" }
                        if let Some(v) = s.scale_corrected {
                            dt { "{t.scale_step}" } dd { "{n(lang, form::fmt_raw(v))}" }
                        }
                        dt { "{t.step1}" } dd { "{n(lang, form::fmt_raw(s.step1_kgm3))}" }
                        dt { "{t.step2}" } dd { "{n(lang, form::fmt_raw(s.step2_hyc))}" }
                        dt { "{t.step3}" } dd { "{n(lang, form::fmt_raw(s.step3_kgm3_hyc))}" }
                        if let Some(v) = s.step4a_dr {
                            dt { "{t.step4a}" } dd { "{n(lang, form::fmt_raw(v))}" }
                        }
                        if let Some(v) = s.step4b_dr60 {
                            dt { "{t.step4b}" } dd { "{n(lang, form::fmt_raw(v))}" }
                        }
                        if let Some(v) = s.step4c_api60 {
                            dt { "{t.step4c}" } dd { "{n(lang, form::fmt_raw(v))}" }
                        }
                        if let Some(v) = s.step5_kgm3_base {
                            dt { "{t.step5}" } dd { "{n(lang, form::fmt_raw(v))}" }
                        }
                    }
                    {
                        let mut rows = vec![(t.corrected_reading, s.corrected_reading)];
                        if let Some(v) = s.scale_corrected {
                            rows.push((t.scale_step, v));
                        }
                        rows.extend([
                            (t.step1, s.step1_kgm3),
                            (t.step2, s.step2_hyc),
                            (t.step3, s.step3_kgm3_hyc),
                        ]);
                        for (l, v) in [(t.step4a, s.step4a_dr), (t.step4b, s.step4b_dr60), (t.step4c, s.step4c_api60), (t.step5, s.step5_kgm3_base)] {
                            if let Some(v) = v {
                                rows.push((l, v));
                            }
                        }
                        // Unidad de cada paso, en el orden de `rows`.
                        let base_unit = format!("kg/m³ @ {}", r.base.label());
                        let units: Vec<String> = rows
                            .iter()
                            .map(|(l, _)| {
                                let l = *l;
                                if l == t.corrected_reading {
                                    read_unit.clone()
                                } else if l == t.step2 || l == t.step4a {
                                    String::new()
                                } else if l == t.step4b {
                                    format!("{} 60/60 °F", t.rd)
                                } else if l == t.step4c {
                                    "°API".into()
                                } else if l == t.step5 {
                                    base_unit.clone()
                                } else {
                                    "kg/m³".into()
                                }
                            })
                            .collect();
                        let mut st = steps::simple_steps(&route, &rows);
                        for (x, u) in st.iter_mut().zip(units) {
                            x.unit = u;
                        }
                        let tsv = steps::to_tsv(lang, VERSION, &route, &inputs, &st);
                        rsx! { CopyButton { lang, tsv } }
                    }
                }
            }
            if let Some(s) = &r.direct {
                details { open: OPEN_STEPS(),
                    summary {
                        span { class: "disc-text",
                            span { class: "disc-title", "{t.steps_summary}" }
                            span { class: "disc-meta", "{t.steps_meta_direct}" }
                        }
                        span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                    }
                    p { class: "hint", "{t.no_hyc_note}" }
                    p { class: "cite", "{table_note}{t.report_rounding}" }
                    dl { class: "steps",
                        dt { "{t.corrected_reading}" } dd { "{n(lang, form::fmt_raw(s.corrected_reading))}" }
                        dt { "{t.observed_kgm3}" } dd { "{n(lang, form::fmt_raw(s.rho_obs))}" }
                        match r.base {
                            Base::F60 => rsx! {
                                dt { "{t.rho60_type2}" } dd { "{n(lang, form::fmt_raw(r.rho60))}" }
                            },
                            Base::C15 | Base::C20 => {
                                let rb = if r.base == Base::C15 { r.rho15 } else { r.rho20 };
                                rsx! {
                                    dt { "{t.density_at} {r.base.label()}, kg/m³ (MPMS 11.1 §11.1.7.2, {t.type_word} 2M)" } dd { "{n(lang, form::fmt_raw(rb))}" }
                                    dt { "{t.rho60_metric}" } dd { "{n(lang, form::fmt_raw(r.rho60))}" }
                                }
                            }
                        }
                        dt { "{t.api_from_rho60}" } dd { "{n(lang, form::fmt_raw(r.api60))}" }
                    }
                    {
                        let mut rows = vec![(t.corrected_reading, s.corrected_reading), (t.observed_kgm3, s.rho_obs)];
                        if r.base == Base::F60 {
                            rows.push((t.rho60_type2, r.rho60));
                        } else {
                            rows.push((t.rho60_metric, r.rho60));
                        }
                        rows.push((t.api_from_rho60, r.api60));
                        let mut st = steps::simple_steps(&route, &rows);
                        let units = [read_unit.clone(), "kg/m³".into(), "kg/m³".into(), "°API".into()];
                        for (x, u) in st.iter_mut().zip(units) {
                            x.unit = u;
                        }
                        let tsv = steps::to_tsv(lang, VERSION, &route, &inputs, &st);
                        rsx! { CopyButton { lang, tsv } }
                    }
                }
            }
        }
    }
}

/// Tabla de un bloque de Conversiones: unidad, redondeado y sin redondear.
#[component]
fn ConvRows(lang: Lang, rows: Vec<conv::Row>, head: Option<&'static str>) -> Element {
    let c = conv::texts(lang);
    let head = head.unwrap_or(c.rounded);
    rsx! {
        table { class: "conv-table",
            thead {
                tr {
                    th { scope: "col", span { class: "sr-only", "{c.unit_col}" } }
                    th { scope: "col", "{head}" }
                    th { scope: "col", "{c.raw}" }
                }
            }
            tbody {
                for r in rows.iter() {
                    tr {
                        th { scope: "row", "{r.unit}" }
                        td { class: "strong", "{r.rounded}" }
                        td { class: "raw", "{r.raw}" }
                    }
                }
            }
        }
    }
}

/// Mensaje de un bloque que no se puede calcular.
fn conv_problem<T>(lang: Lang, out: &conv::Out<T>) -> Option<String> {
    match out {
        conv::Out::NotANumber(s) => Some(i18n::error_text(
            lang,
            &form::FormError::NotANumber(s.clone()),
        )),
        conv::Out::Invalid => Some(conv::texts(lang).invalid.to_string()),
        _ => None,
    }
}

/// Pantalla 4, Conversiones (MPMS 11.1 §11.1.5.1, §11.1.5.3 y §11.1.5.4).
#[component]
fn ConvScreen(conv: Signal<conv::ConvForm>, lang: Lang) -> Element {
    let t = lang.tr();
    let c = conv::texts(lang);
    let f = conv.read().clone();
    let (temp, pres, dens, alpha) = (f.temperature(), f.pressure(), f.density(), f.alpha());
    // MPMS 11.5: densidades con el VCF del grupo y, si hay cantidad, la cantidad.
    let mv_group = form::group_from_key(&f.group);
    let mv = f.densities_11_5();
    let qty = match &mv {
        conv::Out::Ok(d) => f.quantity_11_5(d),
        _ => conv::Out::Empty,
    };
    let mv_from_15 = f.md_unit == "d15";
    let unit_select = |value: String,
                       opts: Vec<(&'static str, &'static str)>,
                       set: fn(&mut conv::ConvForm, String)| {
        rsx! {
            select {
                value: "{value}",
                onchange: move |e| set(&mut conv.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    // El desplegable de unidad junto a un número: el <label> nombra solo el número, así que
    // el desplegable lleva su propio nombre.
    let unit_select_u = |value: String,
                         opts: Vec<(&'static str, &'static str)>,
                         set: fn(&mut conv::ConvForm, String)| {
        rsx! {
            select {
                aria_label: "{lang.tr().unit}",
                value: "{value}",
                onchange: move |e| set(&mut conv.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    rsx! {
        div { class: "cols conv",
            div { class: "col res",
                section { class: "card",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{c.title}" }
                    p { class: "hint", "{c.hint}" }
                    p { class: "cite", "{c.cite}" }
                }
                section { class: "card",
                    h2 { "{c.temperature}" }
                    label { "{c.value}"
                        div { class: "unit",
                            input { r#type: "text", value: "{f.t}", oninput: move |e| conv.write().t = e.value() }
                            {unit_select_u(f.t_unit.clone(), vec![("C", "°C"), ("F", "°F")], |c, v| c.t_unit = v)}
                        }
                    }
                    if let conv::Out::Ok(x) = &temp {
                        ConvRows { lang, rows: conv::temperature_rows(lang, x) }
                        if !x.in_limits {
                            p { class: "warn", "{c.out_t}" }
                        }
                        h3 { "{c.ipts68}" }
                        ConvRows { lang, rows: conv::ipts68_rows(lang, x), head: c.rounded_ipts }
                        p { class: "hint", "{c.ipts68_hint}" }
                    }
                    if let Some(e) = conv_problem(lang, &temp) {
                        p { class: "error", "{e}" }
                    }
                }
                section { class: "card",
                    h2 { "{c.pressure}" }
                    label { "{c.value}"
                        div { class: "unit",
                            input { r#type: "text", inputmode: "decimal", value: "{f.p}", oninput: move |e| conv.write().p = e.value() }
                            {unit_select_u(f.p_unit.clone(), vec![("psig", "psig"), ("kpa", "kPa"), ("bar", "bar")], |c, v| c.p_unit = v)}
                        }
                    }
                    p { class: "hint", "{c.pressure_hint}" }
                    if let conv::Out::Ok(x) = &pres {
                        ConvRows { lang, rows: conv::pressure_rows(lang, x) }
                        if !x.in_limits {
                            p { class: "warn", "{c.out_p}" }
                        }
                    }
                    if let Some(e) = conv_problem(lang, &pres) {
                        p { class: "error", "{e}" }
                    }
                }
            }
            div { class: "col res",
                section { class: "card",
                    h2 { "{c.density}" }
                    label { "{c.value}"
                        div { class: "unit",
                            input { r#type: "text", inputmode: "decimal", value: "{f.d}", oninput: move |e| conv.write().d = e.value() }
                            {unit_select_u(f.d_unit.clone(), vec![("api", "°API"), ("dr", t.rd), ("kgm3", "kg/m³")], |c, v| c.d_unit = v)}
                        }
                    }
                    p { class: "hint", "{c.density_hint}" }
                    if let conv::Out::Ok(x) = &dens {
                        ConvRows { lang, rows: conv::density_rows(lang, x, t.rd) }
                        if !x.in_limits {
                            p { class: "warn", "{c.out_d}" }
                        }
                    }
                    if let Some(e) = conv_problem(lang, &dens) {
                        p { class: "error", "{e}" }
                    }
                }
                section { class: "card",
                    h2 { "{c.alpha}" }
                    label { "{c.value}"
                        div { class: "unit",
                            input { r#type: "text", inputmode: "decimal", value: "{f.a}", oninput: move |e| conv.write().a = e.value() }
                            {unit_select_u(f.a_unit.clone(), vec![("F", "×10⁻⁶ 1/°F"), ("C", "×10⁻⁶ 1/°C")], |c, v| c.a_unit = v)}
                        }
                    }
                    p { class: "hint", "{c.alpha_hint}" }
                    if let conv::Out::Ok(x) = &alpha {
                        ConvRows { lang, rows: conv::alpha_rows(lang, x) }
                        if !x.in_limits {
                            p { class: "warn", "{c.out_a}" }
                        }
                    }
                    if let Some(e) = conv_problem(lang, &alpha) {
                        p { class: "error", "{e}" }
                    }
                }
                section { class: "card",
                    h2 { "{c.mv_title}" }
                    p { class: "hint", "{c.mv_hint}" }
                    label { "{c.mv_density}"
                        div { class: "unit",
                            input { r#type: "text", inputmode: "decimal", value: "{f.md}", oninput: move |e| conv.write().md = e.value() }
                            {unit_select_u(f.md_unit.clone(), vec![("api", "°API @ 60 °F"), ("dr", t.rd), ("d15", "kg/m³ @ 15 °C")], |c, v| c.md_unit = v)}
                        }
                    }
                    label { "{c.mv_group}"
                        select {
                            value: "{f.group}",
                            onchange: move |e| conv.write().group = e.value(),
                            for g in [Group::Crude, Group::Product, Group::Lubricant] {
                                option {
                                    value: form::group_key(g),
                                    selected: g == mv_group,
                                    "{i18n::group_option(lang, g, Some(&conv::vcf_table(mv_from_15, g)))}"
                                }
                            }
                        }
                    }
                    label { "{c.mv_qty}"
                        div { class: "unit",
                            input { r#type: "text", inputmode: "decimal", value: "{f.q}", oninput: move |e| conv.write().q = e.value() }
                            select {
                                aria_label: "{lang.tr().unit}",
                                value: "{f.q_unit}",
                                onchange: move |e| conv.write().q_unit = e.value(),
                                for (k, _, label) in conv::QTY_UNITS {
                                    option { value: k, selected: k == f.q_unit, "{label}" }
                                }
                            }
                        }
                    }
                    if let Some(h) = i18n::qty_hint(lang, &f.q) {
                        p { class: "hint", "{h}" }
                    }
                    label { "{c.mv_mass}"
                        {unit_select(f.mass.clone(), vec![("vacio", c.mv_vacuum), ("aire", c.mv_air)], |c, v| c.mass = v)}
                    }
                    if let conv::Out::Ok(d) = &mv {
                        h3 { "{c.mv_dens_head}" }
                        ConvRows { lang, rows: conv::mv_density_rows(lang, d, mv_group, t.rd), head: c.mv_rounded }
                        if let conv::Out::Ok(q) = &qty {
                            h3 { "{c.mv_qty_head}" }
                            ConvRows { lang, rows: conv::qty_rows(lang, q), head: c.mv_rounded }
                            p { class: "hint", "{c.mv_kg_note}" }
                            // Desde °API o DR, los dos volúmenes pesan lo mismo (Ec. 31 y 33).
                            if f.in_air() && d.vcf_from_15 {
                                p { class: "hint", "{c.mv_air_note}" }
                            }
                        }
                        h3 { "{c.mv_factors_head}" }
                        ConvRows { lang, rows: conv::factor_rows(lang, &api_core::mpms11_5::factors(d, f.in_air())), head: c.mv_sig }
                    }
                    match &mv {
                        conv::Out::Invalid => rsx! { p { class: "error", "{c.mv_invalid}" } },
                        other => rsx! {
                            if let Some(e) = conv_problem(lang, other) {
                                p { class: "error", "{e}" }
                            }
                        },
                    }
                    match &qty {
                        conv::Out::Invalid => rsx! { p { class: "error", "{c.mv_bad_qty}" } },
                        other => rsx! {
                            if let Some(e) = conv_problem(lang, other) {
                                p { class: "error", "{e}" }
                            }
                        },
                    }
                    p { class: "cite", "{c.mv_cite}" }
                }
            }
        }
        FormTools {
            lang,
            query: conv.read().to_query(),
            clear_query: conv.read().cleared().to_query(),
            on_clear: move |_| {
                let c = conv.read().cleared();
                conv.set(c);
            },
        }
    }
}

/// Pantalla 5, Tanque (MPMS 12.1.1): de la tabla de aforo al peso o la masa neta, en tierra o
/// en la cisterna de un buque (§9.3).
#[component]
fn TankScreen(tank: Signal<tank::TankForm>, lang: Lang) -> Element {
    let c = tank::texts(lang);
    let f = tank.read().clone();
    let base = f.base();
    let vu = tank::vol_unit(base);
    let tu = tank::temp_unit(base);
    let wu = if base == api_core::mpms12_1_1::TankBase::F60 {
        "lb"
    } else {
        "kg"
    };
    let d_unit = f.density_unit();
    let group = f.group();
    let result = f.compute();
    let pick =
        |value: String, opts: Vec<(&'static str, String)>, set: fn(&mut tank::TankForm, String)| {
            rsx! {
                select {
                    value: "{value}",
                    onchange: move |e| set(&mut tank.write(), e.value()),
                    for (k, label) in opts {
                        option { value: k, selected: k == value, "{label}" }
                    }
                }
            }
        };
    // Desplegable sin etiqueta visible propia (lo nombra el título de su tarjeta).
    let pick_named = |name: &'static str,
                      value: String,
                      opts: Vec<(&'static str, String)>,
                      set: fn(&mut tank::TankForm, String)| {
        rsx! {
            select {
                aria_label: "{name}",
                value: "{value}",
                onchange: move |e| set(&mut tank.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    let input = |value: String, set: fn(&mut tank::TankForm, String)| {
        rsx! {
            input { r#type: "text", inputmode: "decimal", value: "{value}", oninput: move |e| set(&mut tank.write(), e.value()) }
        }
    };
    // Campos con signo (temperaturas, FRA): sin teclado decimal, que en el iPhone no trae
    // el signo menos.
    let input_signed = |value: String, set: fn(&mut tank::TankForm, String)| {
        rsx! {
            input { r#type: "text", value: "{value}", oninput: move |e| set(&mut tank.write(), e.value()) }
        }
    };
    let vessel = f.is_vessel();
    let (title, hint, cite) = if vessel {
        (c.title_vessel, c.hint_vessel, c.cite_vessel)
    } else {
        (c.title, c.hint, c.cite)
    };
    let mut roof_opts: Vec<(&'static str, String)> =
        vec![("no", c.roof_none.into()), ("fra", c.roof_fra.into())];
    if base == api_core::mpms12_1_1::TankBase::F60 {
        roof_opts.push(("ref", c.roof_ref.into()));
    }
    roof_opts.push(("frc", c.roof_frc.into()));
    let d_opts: Vec<(&'static str, String)> = tank::density_units(base)
        .iter()
        .map(|k| (*k, tank::density_label(lang, k)))
        .collect();
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{title}" }
                    p { class: "hint", "{hint}" }
                    label { "{c.kind}"
                        {pick(f.kind.clone(), vec![("tierra", c.kind_shore.into()), ("buque", c.kind_vessel.into())], |w, v| w.kind = v)}
                    }
                    div { class: "row",
                        label { "{c.base}"
                            {pick(f.base.clone(), vec![("60F", "60 °F (bbl)".into()), ("15C", "15 °C (m³)".into()), ("20C", "20 °C (m³)".into())], |w, v| w.set_base(v))}
                        }
                        label { "{c.group}"
                            select {
                                value: "{f.group}",
                                onchange: move |e| tank.write().group = e.value(),
                                for g in [Group::Crude, Group::Product, Group::Lubricant] {
                                    option {
                                        value: form::group_key(g),
                                        selected: g == group,
                                        "{i18n::group_option(lang, g, Some(&tank::ctpl_table(base, d_unit, g)))}"
                                    }
                                }
                            }
                        }
                    }
                    h3 { "{c.gauge_head}" }
                    label { "{c.tov} ({vu})"
                        {input(f.tov.clone(), |w, v| w.tov = v)}
                    }
                    if let Some(h) = i18n::qty_hint(lang, &f.tov) {
                        p { class: "hint", "{h}" }
                    }
                    if vessel {
                        label { "{c.trim} ({vu})"
                            {input(f.trim.clone(), |w, v| w.trim = v)}
                        }
                        p { class: "hint", "{c.trim_hint}" }
                    }
                    label { "{c.fw} ({vu})"
                        {input(f.fw.clone(), |w, v| w.fw = v)}
                    }
                    if let Some(h) = i18n::qty_hint(lang, &f.fw) {
                        p { class: "hint", "{h}" }
                    }
                    h3 { "{c.liquid_head}" }
                    label { "{c.density}"
                        div { class: "unit",
                            {input(f.d.clone(), |w, v| w.d = v)}
                            {pick_named(lang.tr().unit, d_unit.to_string(), d_opts, |w, v| w.d_unit = v)}
                        }
                    }
                    label { "{c.tl} ({tu})"
                        {input_signed(f.tl.clone(), |w, v| w.tl = v)}
                    }
                    label { "{c.sw}"
                        {input(f.sw.clone(), |w, v| w.sw = v)}
                    }
                }
                if !vessel {
                section { class: "card",
                    h2 { "{c.shell_head}" }
                    label { "{c.shell_apply}"
                        {pick(f.ctsh.clone(), vec![("si", c.yes.into()), ("no", c.no_ctsh.into())], |w, v| w.ctsh = v)}
                    }
                    p { class: "hint", "{c.shell_hint}" }
                    if f.shell_on() {
                        label { "{c.insulation}"
                            {pick(f.insulated.clone(), vec![("no", c.not_insulated.into()), ("si", c.insulated.into())], |w, v| w.insulated = v)}
                        }
                        if f.is_insulated() {
                            p { class: "hint", "{c.insulated_hint}" }
                        }
                        if !f.is_insulated() {
                            label { "{c.ta} ({tu})"
                                {input_signed(f.ta.clone(), |w, v| w.ta = v)}
                            }
                        }
                        label { "{c.tref} ({tu})"
                            {input_signed(f.tref.clone(), |w, v| w.tref = v)}
                        }
                        p { class: "hint", "{c.tref_hint}" }
                        label { "{c.material}"
                            {pick(f.material.clone(), vec![
                                ("carbono", c.mat_carbon.into()),
                                ("inox304", c.mat_304.into()),
                                ("inox316", c.mat_316.into()),
                                ("monel", c.mat_monel.into()),
                                ("otro", c.mat_other.into()),
                            ], |w, v| w.material = v)}
                        }
                        if f.material == "otro" {
                            label { "{c.alpha} (1/{tu})"
                                {input(f.alpha.clone(), |w, v| w.alpha = v)}
                            }
                        }
                    }
                }
                section { class: "card",
                    h2 { "{c.roof_head}" }
                    {pick_named(c.roof_head, f.roof_key().to_string(), roof_opts, |w, v| w.roof = v)}
                    if f.roof_key() == "ref" {
                        div { class: "row",
                            label { "{c.api_ref}"
                                {input(f.api_ref.clone(), |w, v| w.api_ref = v)}
                            }
                            label { "{c.bbl_api}"
                                {input(f.bbl_api.clone(), |w, v| w.bbl_api = v)}
                            }
                        }
                        p { class: "hint", "{c.ref_hint}" }
                    }
                    if f.roof_key() == "fra" {
                        label { "{c.fra} ({vu})"
                            {input_signed(f.fra.clone(), |w, v| w.fra = v)}
                        }
                        p { class: "hint", "{c.fra_hint}" }
                    }
                    if f.roof_key() == "frc" {
                        label { "{c.roof_weight} ({wu})"
                            {input(f.roof_w.clone(), |w, v| w.roof_w = v)}
                        }
                        if let Some(h) = i18n::qty_hint(lang, &f.roof_w) {
                            p { class: "hint", "{h}" }
                        }
                        p { class: "hint", "{c.frc_hint}" }
                    }
                }
                }
                section { class: "card",
                    h2 { "{c.mass_head}" }
                    div { class: "row",
                        {pick_named(c.mass_head, f.mass.clone(), vec![("aire", c.mass_air.into()), ("vacio", c.mass_vacuum.into())], |w, v| w.mass = v)}
                        label { "{c.tons}"
                            {pick(f.tons.clone(), vec![("lt", "LT".into()), ("mt", "MT".into()), ("st", "ST".into())], |w, v| w.tons = v)}
                        }
                    }
                    FormTools {
                        lang,
                        query: tank.read().to_query(),
                        clear_query: tank.read().cleared().to_query(),
                        on_clear: move |_| {
                            let c = tank.read().cleared();
                            tank.set(c);
                        },
                    }
                }
            }
            div { class: "col res",
                section { class: "card results tank-out",
                    h2 { "{c.results}" }
                    if f.is_empty() {
                        p { class: "hint", "{c.empty}" }
                    } else {
                        match &result {
                            Ok(r) => rsx! {
                                h3 { "{c.factors_head}" }
                                ConvRows { lang, rows: tank::factor_rows(lang, &f, r), head: c.chain }
                                for note in tank::shell_notes(lang, &f, r) {
                                    p { class: "hint", "{note}" }
                                }
                                ZoneWarnings { lang, group, rho60: r.densities.kgm3_60, t_f: r.vcf.t_f, p_psig: 0.0 }
                                h3 { "{c.volumes_head}" }
                                ConvRows { lang, rows: tank::volume_rows(lang, &f, r), head: c.reported }
                                h3 { "{c.mass_result_head}" }
                                ConvRows { lang, rows: tank::mass_rows(lang, &f, r), head: c.reported }
                                p { class: "hint", "{c.chain_note}" }
                                if base == api_core::mpms12_1_1::TankBase::C20 {
                                    p { class: "hint", "{c.c20_note}" }
                                }
                                p { class: "cite", "{cite}" }
                                {
                                    let st = tank::tank_steps(lang, &f, r);
                                    let tsv = steps::to_tsv(lang, VERSION, "API MPMS 12.1.1 (2019)", &tank::tank_inputs(lang, &f), &st);
                                    rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Err(tank::TankProblem::Missing(k)) => rsx! { p { class: "hint", "{c.missing}: {tank::missing_name(lang, k)}." } },
                            Err(tank::TankProblem::NotANumber(s)) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                            Err(tank::TankProblem::BadVolumes) => rsx! { p { class: "error", "{c.bad_volumes}" } },
                            Err(tank::TankProblem::BadAlpha) => rsx! { p { class: "error", "{c.bad_alpha}" } },
                            Err(tank::TankProblem::NegativeGov) => rsx! { p { class: "error", "{c.negative_gov}" } },
                            Err(tank::TankProblem::Invalid(e)) => rsx! { p { class: "error", "{invalid_text(lang, c.invalid, e)}" } },
                        }
                    }
                }
            }
        }
    }
}

/// Error de un cálculo que la norma no define: con un límite de MPMS 11.1, el texto con su
/// valor y su sección; si no (lectura o dato que no vale), el aviso general de la pantalla.
fn invalid_text(lang: Lang, general: &str, e: &api_core::OutOfRange) -> String {
    if e.cite().is_some() {
        i18n::error_text(lang, &form::FormError::Range(e.clone()))
    } else {
        general.to_string()
    }
}

/// Pantalla 7, Medidor (MPMS 12.2): tiquete de medición por el método discreto y repetibilidad
/// de una prueba de medidor.
#[component]
fn MeterScreen(meter: Signal<meter::MeterForm>, lang: Lang) -> Element {
    let c = meter::texts(lang);
    let f = meter.read().clone();
    let base = f.base();
    let vu = meter::vol_unit(base);
    let tu = meter::temp_unit(base);
    let pl = meter::p_label(&f.p_unit);
    let d_unit = f.density_unit();
    let group = f.group();
    let result = f.compute();
    let rep = f.repeatability();
    let prove = f.prove_run();
    let (tp_label, pp_label) = if f.prover == "maestro" {
        (c.tmm, c.pmm)
    } else {
        (c.tp, c.pp)
    };
    let metric = base != api_core::d1298::Base::F60;
    let (gl_def, e_def) = meter::steel_defaults(&f.material, metric, api_core::PressureUnit::Psig);
    let gl_hint = gl_def
        .map(|g| i18n::n(lang, format!("{:.2}", g * 1e6)))
        .unwrap_or_default();
    let e_hint = e_def
        .map(|e| {
            let e = meter::steel_defaults(&f.material, metric, meter::pressure_unit(&f.p_unit))
                .1
                .unwrap_or(e);
            i18n::n(lang, format!("{e:.0}"))
        })
        .unwrap_or_default();
    let pick = |value: String,
                opts: Vec<(&'static str, String)>,
                set: fn(&mut meter::MeterForm, String)| {
        rsx! {
            select {
                value: "{value}",
                onchange: move |e| set(&mut meter.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    // Desplegable sin etiqueta propia (lo nombra el texto dado).
    let pick_named = |name: &'static str,
                      value: String,
                      opts: Vec<(&'static str, String)>,
                      set: fn(&mut meter::MeterForm, String)| {
        rsx! {
            select {
                aria_label: "{name}",
                value: "{value}",
                onchange: move |e| set(&mut meter.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    let input = |value: String, set: fn(&mut meter::MeterForm, String)| {
        rsx! {
            input { r#type: "text", inputmode: "decimal", value: "{value}", oninput: move |e| set(&mut meter.write(), e.value()) }
        }
    };
    // Campos con signo (temperaturas, FRA): sin teclado decimal, que en el iPhone no trae
    // el signo menos.
    let input_signed = |value: String, set: fn(&mut meter::MeterForm, String)| {
        rsx! {
            input { r#type: "text", value: "{value}", oninput: move |e| set(&mut meter.write(), e.value()) }
        }
    };
    let d_opts: Vec<(&'static str, String)> = meter::density_units(base)
        .iter()
        .map(|k| (*k, meter::density_label(lang, k, base)))
        .collect();
    let p_opts = vec![
        ("psi", "psig".to_string()),
        ("kpa", "kPa".to_string()),
        ("bar", "bar".to_string()),
    ];
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{c.title}" }
                    p { class: "hint", "{c.hint}" }
                    div { class: "row",
                        label { "{c.base}"
                            {pick(f.base.clone(), vec![("60F", "60 °F (bbl)".into()), ("15C", "15 °C (m³)".into()), ("20C", "20 °C (m³)".into())], |w, v| w.set_base(v))}
                        }
                        label { "{c.group}"
                            select {
                                value: "{f.group}",
                                onchange: move |e| meter.write().group = e.value(),
                                for g in [Group::Crude, Group::Product, Group::Lubricant] {
                                    option {
                                        value: form::group_key(g),
                                        selected: g == group,
                                        "{i18n::group_option(lang, g, None)}"
                                    }
                                }
                            }
                        }
                    }
                    h3 { "{c.volume_head}" }
                    label { "{c.iv_mode}"
                        {pick(f.iv_mode.clone(), vec![("iv", c.iv_direct.into()), ("lecturas", c.iv_readings.into())], |w, v| w.iv_mode = v)}
                    }
                    if f.uses_readings() {
                        div { class: "row",
                            label { "{c.mro} ({vu})"
                                {input(f.mro.clone(), |w, v| w.mro = v)}
                            }
                            label { "{c.mrc} ({vu})"
                                {input(f.mrc.clone(), |w, v| w.mrc = v)}
                            }
                        }
                        for h in [i18n::qty_hint(lang, &f.mro), i18n::qty_hint(lang, &f.mrc)].into_iter().flatten() {
                            p { class: "hint", "{h}" }
                        }
                        label { "{c.roll} ({vu})"
                            {input(f.roll.clone(), |w, v| w.roll = v)}
                        }
                        p { class: "hint", "{c.roll_hint}" }
                        if matches!((form::parse_num(&f.mro), form::parse_num(&f.mrc)), (Some(o), Some(c)) if c < o) && !f.rolled_over() {
                            p { class: "warn", role: "status", "{c.roll_needed}" }
                        }
                    } else {
                        label { "{c.iv} ({vu})"
                            {input(f.iv.clone(), |w, v| w.iv = v)}
                        }
                        if let Some(h) = i18n::qty_hint(lang, &f.iv) {
                            p { class: "hint", "{h}" }
                        }
                    }
                    div { class: "row",
                        label { "{c.factor}"
                            {pick(f.factor.clone(), vec![("mf", c.factor_mf.into()), ("cmf", c.factor_cmf.into())], |w, v| w.factor = v)}
                        }
                        label { "{c.mf}"
                            {input(f.mf.clone(), |w, v| w.mf = v)}
                        }
                    }
                    p { class: "hint", "{c.mf_hint}" }
                    label { "{c.comp}"
                        {pick(f.comp.clone(), vec![("no", c.comp_no.into()), ("t", c.comp_t.into()), ("p", c.comp_p.into()), ("tp", c.comp_tp.into())], |w, v| w.comp = v)}
                    }
                    if f.factor == "cmf" || f.comp != "no" {
                        p { class: "hint", "{c.comp_hint}" }
                    }
                    label { "{c.t} ({tu})"
                        {input_signed(f.t.clone(), |w, v| w.t = v)}
                    }
                    label { "{c.p}"
                        div { class: "unit",
                            {input(f.p.clone(), |w, v| w.p = v)}
                            {pick_named(lang.tr().unit, f.p_unit.clone(), p_opts, |w, v| w.set_p_unit(v))}
                        }
                    }
                    p { class: "hint", "{c.avg_hint}" }
                    h3 { "{c.liquid_head}" }
                    label { "{c.density}"
                        div { class: "unit",
                            {input(f.d.clone(), |w, v| w.d = v)}
                            {pick_named(lang.tr().unit, d_unit.to_string(), d_opts, |w, v| w.d_unit = v)}
                        }
                    }
                    if f.hydrometer() {
                        label { "{c.d_t} ({tu})"
                            {input_signed(f.d_t.clone(), |w, v| w.d_t = v)}
                        }
                        p { class: "hint", "{c.hid_hint}" }
                    } else if f.observed() {
                        div { class: "row",
                            label { "{c.d_t} ({tu})"
                                {input_signed(f.d_t.clone(), |w, v| w.d_t = v)}
                            }
                            label { "{c.d_p} ({pl})"
                                {input(f.d_p.clone(), |w, v| w.d_p = v)}
                            }
                        }
                        p { class: "hint", "{c.obs_hint}" }
                    }
                    label { "{c.sw}"
                        {input(f.sw.clone(), |w, v| w.sw = v)}
                    }
                }
                section { class: "card",
                    h2 { "{c.proving_head}" }
                    label { "{c.prove_mode}"
                        {pick(f.prove.clone(), vec![("rep", c.prove_rep.into()), ("run", c.prove_run.into())], |w, v| w.prove = v)}
                    }
                    if f.prove == "run" {
                        p { class: "hint", "{c.prove_run_hint}" }
                        label { "{c.prover}"
                            {pick(f.prover.clone(), vec![("interno", c.prover_int.into()), ("cautivo", c.prover_cap.into()), ("doble", c.prover_dbl.into()), ("tanque", c.prover_tank.into()), ("maestro", c.prover_mm.into())], |w, v| w.prover = v)}
                        }
                        if f.prover == "maestro" {
                            p { class: "hint", "{c.mm_hint}" }
                            div { class: "row",
                                label { "{c.nmm}"
                                    {input(f.nmm.clone(), |w, v| w.nmm = v)}
                                }
                                label { "{c.nkfmm} ({c.per_pulse}/{vu})"
                                    {input(f.nkfmm.clone(), |w, v| w.nkfmm = v)}
                                }
                            }
                            label { "{c.mmf_label}"
                                {input(f.mmf.clone(), |w, v| w.mmf = v)}
                            }
                            label { "{c.nkf} ({c.per_pulse}/{vu})"
                                {input(f.nkf.clone(), |w, v| w.nkf = v)}
                            }
                        } else {
                            div { class: "row",
                                label { "{c.bpv} ({vu})"
                                    {input(f.bpv.clone(), |w, v| w.bpv = v)}
                                }
                                label { "{c.nkf} ({c.per_pulse}/{vu})"
                                    {input(f.nkf.clone(), |w, v| w.nkf = v)}
                                }
                            }
                        }
                        if f.prover == "tanque" {
                            p { class: "hint", "{c.tank_hint}" }
                        }
                        label { "{c.pulses}"
                            {input(f.pulses.clone(), |w, v| w.pulses = v)}
                        }
                        div { class: "row",
                            label { "{tp_label} ({tu})"
                                {input_signed(f.tp.clone(), |w, v| w.tp = v)}
                            }
                            if f.prover != "tanque" {
                                label { "{pp_label} ({pl})"
                                    {input(f.pp.clone(), |w, v| w.pp = v)}
                                }
                            }
                        }
                        div { class: "row",
                            label { "{c.tm} ({tu})"
                                {input_signed(f.tm.clone(), |w, v| w.tm = v)}
                            }
                            label { "{c.pm} ({pl})"
                                {input(f.pm.clone(), |w, v| w.pm = v)}
                            }
                        }
                        label { "{c.dp} (kg/m³ @ {base.label()})"
                            {input(f.dp.clone(), |w, v| w.dp = v)}
                        }
                        if f.prover == "cautivo" {
                            div { class: "row",
                                label { "{c.td_rod} ({tu})"
                                    {input_signed(f.td_rod.clone(), |w, v| w.td_rod = v)}
                                }
                                label { "{meter::per_degree(c.gld, base)}"
                                    {input(f.gld.clone(), |w, v| w.gld = v)}
                                }
                            }
                        }
                        if f.prover != "maestro" {
                        label { "{c.material}"
                            {pick(f.material.clone(), vec![("carbono", c.mat_carbon.into()), ("inox304", c.mat_304.into()), ("inox316", c.mat_316.into()), ("17-4ph", c.mat_174.into()), ("otro", c.mat_other.into())], |w, v| w.material = v)}
                        }
                        div { class: "row",
                            label { "{meter::per_degree(c.gl, base)}"
                                input { r#type: "text", inputmode: "decimal", placeholder: "{gl_hint}", value: "{f.gl}", oninput: move |e| meter.write().gl = e.value() }
                            }
                            if f.wall_stretches() {
                                label { "{c.e_mod} ({pl})"
                                    input { r#type: "text", inputmode: "decimal", placeholder: "{e_hint}", value: "{f.e}", oninput: move |e| meter.write().e = e.value() }
                                }
                            }
                        }
                        if f.wall_stretches() {
                            div { class: "row",
                                label { "{c.od}"
                                    {input(f.od.clone(), |w, v| w.od = v)}
                                }
                                label { "{c.wt}"
                                    {input(f.wt.clone(), |w, v| w.wt = v)}
                                }
                            }
                        }
                        }
                        match &prove {
                            None => rsx! {},
                            Some(Ok(r)) => rsx! {
                                div { class: "results tank-out",
                                    ConvRows { lang, rows: meter::prove_rows(lang, r), head: c.reported }
                                }
                                p { class: "cite", "{c.cite_prove}" }
                            },
                            Some(Err(meter::MeterProblem::Missing(k))) => rsx! { p { class: "hint", "{c.missing}: {meter::missing_name(lang, k)}." } },
                            Some(Err(meter::MeterProblem::NotANumber(s))) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                            Some(Err(meter::MeterProblem::Invalid(e))) => rsx! { p { class: "error", "{invalid_text(lang, c.invalid, e)}" } },
                            Some(Err(e)) => rsx! { p { class: "error", "{meter::problem_text(lang, e).unwrap_or_default()}" } },
                        }
                    } else {
                    p { class: "hint", "{c.proving_hint}" }
                    label { "{c.runs_kind}"
                        {pick(f.runs_kind.clone(), vec![("imf", c.runs_imf.into()), ("pulsos", c.runs_pulses.into())], |w, v| w.runs_kind = v)}
                    }
                    label { "{c.runs}"
                        textarea { rows: "3", value: "{f.runs}", oninput: move |e| meter.write().runs = e.value() }
                    }
                    match &rep {
                        None => rsx! {},
                        Some(Ok(r)) => rsx! {
                            div { class: "results tank-out",
                                ConvRows { lang, rows: meter::repeat_rows(lang, &f, r), head: c.reported }
                            }
                            match meter::repeat_verdict(lang, r) {
                                (Some(false), text) => rsx! { p { class: "warn", "{text}" } },
                                (_, text) => rsx! { p { class: "hint", "{text}" } },
                            }
                            p { class: "cite", "{c.cite_proving}" }
                        },
                        Some(Err(meter::MeterProblem::Missing(k))) => rsx! { p { class: "hint", "{c.missing}: {meter::missing_name(lang, k)}." } },
                        Some(Err(meter::MeterProblem::NotANumber(s))) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                        Some(Err(e)) => rsx! { p { class: "error", "{meter::problem_text(lang, e).unwrap_or_default()}" } },
                    }
                    }
                    FormTools {
                        lang,
                        query: meter.read().to_query(),
                        clear_query: meter.read().cleared().to_query(),
                        on_clear: move |_| {
                            let c = meter.read().cleared();
                            meter.set(c);
                        },
                    }
                }
            }
            div { class: "col res",
                section { class: "card results tank-out",
                    h2 { "{c.results}" }
                    if f.is_empty() {
                        p { class: "hint", "{c.empty}" }
                    } else {
                        match &result {
                            Ok(r) => rsx! {
                                h3 { "{c.factors_head}" }
                                ConvRows { lang, rows: meter::factor_rows(lang, &f, r), head: c.reported }
                                ZoneWarnings { lang, group, rho60: r.rho60, t_f: r.vcf.t_f, p_psig: r.vcf.p_psig }
                                h3 { "{c.volumes_head}" }
                                ConvRows { lang, rows: meter::volume_rows(lang, &f, r), head: c.reported }
                                h3 { "{c.density_head}" }
                                ConvRows { lang, rows: meter::density_rows(lang, &f, r), head: c.reported }
                                if let Some(note) = meter::wet_note(lang, &f) {
                                    p { class: "warn", "{note}" }
                                }
                                p { class: "hint", "{c.chain_note}" }
                                p { class: "cite", "{c.cite}" }
                                {
                                    let st = meter::meter_steps(lang, &f, r);
                                    let tsv = steps::to_tsv(lang, VERSION, "API MPMS 12.2 (2021)", &meter::meter_inputs(lang, &f), &st);
                                    rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Err(meter::MeterProblem::Missing(k)) => rsx! { p { class: "hint", "{c.missing}: {meter::missing_name(lang, k)}." } },
                            Err(meter::MeterProblem::NotANumber(s)) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                            Err(meter::MeterProblem::Invalid(e)) => rsx! { p { class: "error", "{invalid_text(lang, c.invalid, e)}" } },
                            Err(e) => rsx! { p { class: "error", "{meter::problem_text(lang, e).unwrap_or_default()}" } },
                        }
                    }
                }
            }
        }
    }
}

/// Pantalla descrita por datos (`modules`): un modo, sus campos y sus bloques de resultado.
#[component]
fn ModuleScreen(
    mods: Signal<std::collections::BTreeMap<String, modules::ModForm>>,
    screen: Screen,
    lang: Lang,
) -> Element {
    let Some(spec) = modules::spec(screen) else {
        return rsx! {};
    };
    let key = screen.key();
    let f = mods.read().get(key).cloned().unwrap_or_else(|| spec.form());
    let empty = spec.is_empty(&f);
    let result = (spec.compute)(&f, lang);
    let fields = spec.visible(&f);
    let set = move |k: &'static str, v: String| {
        let mut mods = mods;
        let mut m = mods.write();
        m.entry(key.to_string())
            .or_insert_with(|| spec.form())
            .set(k, v);
    };
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{modules::pick(lang, &spec.title)}" }
                    p { class: "hint", "{modules::pick(lang, &spec.intro)}" }
                    div { class: "mod-fields",
                    for x in fields {
                        label { class: if x.half { "half" } else { "" },
                            span { "{modules::pick(lang, &x.label)}" }
                            match x.kind {
                                modules::Kind::Choice(opts) => rsx! {
                                    select {
                                        value: "{f.get(x.key)}",
                                        onchange: move |e| set(x.key, e.value()),
                                        for (k, t) in opts.iter() {
                                            option { value: *k, selected: *k == f.get(x.key), "{modules::pick(lang, t)}" }
                                        }
                                    }
                                },
                                modules::Kind::Area | modules::Kind::Named => rsx! {
                                    textarea { rows: "4", value: "{f.get(x.key)}", oninput: move |e| set(x.key, e.value()) }
                                },
                                modules::Kind::Num => rsx! {
                                    input { r#type: "text", inputmode: if x.signed { None } else { Some("decimal") }, value: "{f.get(x.key)}", oninput: move |e| set(x.key, e.value()) }
                                },
                            }
                        }
                        if let Some(h) = x.qty_hint(lang, &f) {
                            p { class: "hint", "{h}" }
                        }
                        if let Some(h) = x.hint {
                            p { class: "hint", "{modules::pick(lang, &h)}" }
                        }
                    }
                    }
                    FormTools {
                        lang,
                        query: spec.to_query(&f),
                        clear_query: spec.to_query(&spec.cleared(&f)),
                        on_clear: move |_| {
                            let mut mods = mods;
                            let c = spec.cleared(&mods.read().get(key).cloned().unwrap_or_else(|| spec.form()));
                            mods.write().insert(key.to_string(), c);
                        },
                    }
                }
            }
            div { class: "col res",
                section { class: "card results tank-out",
                    h2 { "{modules::pick(lang, &RESULT)}" }
                    if empty {
                        p { class: "hint", "{modules::pick(lang, &EMPTY)}" }
                    } else {
                        match &result {
                            Ok(blocks) => rsx! {
                                for b in blocks.iter() {
                                    h3 { "{b.title}" }
                                    ConvRows { lang, rows: b.rows.clone(), head: Some(modules::pick(lang, &REPORTED)) }
                                    for note in b.notes.iter() {
                                        p { class: "hint", "{note}" }
                                    }
                                }
                                p { class: "cite", "{modules::localize_cite(lang, &(spec.cite)(&f, lang))}" }
                                if let Some(st) = (spec.steps)(&f, lang).filter(|s| !s.is_empty()) {
                                    {
                                        let cite = modules::localize_cite(lang, &(spec.cite)(&f, lang));
                                        let tsv = steps::to_tsv(lang, VERSION, &cite, &spec.inputs(lang, &f), &st);
                                        rsx! { StepsPanel { lang, meta: modules::pick(lang, &STEPS_META).to_string(), steps: st, tsv } }
                                    }
                                }
                            },
                            Err(modules::Problem::Missing(k)) => rsx! { p { class: "hint", "{modules::pick(lang, &MISSING)}: {spec.label(lang, k)}." } },
                            Err(modules::Problem::NotANumber(s)) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                            Err(modules::Problem::Bad(m)) => rsx! { p { class: "error", "{m}" } },
                            Err(p) => rsx! { p { class: "error", "{modules::problem_text(spec, lang, p).unwrap_or_default()}" } },
                        }
                    }
                }
            }
        }
    }
}

const EMPTY: modules::T3 = [
    "Escribe los datos para ver el resultado.",
    "Enter the data to see the result.",
    "Escreva os dados para ver o resultado.",
];
const MISSING: modules::T3 = ["Falta", "Missing", "Falta"];
const STEPS_META: modules::T3 = [
    "Pasos con las secciones de la norma; los valores intermedios van sin redondear, salvo donde la norma los redondea.",
    "Steps with the standard's sections; intermediate values are unrounded, except where the standard rounds them.",
    "Passos com as seções da norma; os valores intermediários vão sem arredondar, salvo onde a norma os arredonda.",
];
const RESULT: modules::T3 = ["Resultado", "Result", "Resultado"];
const REPORTED: modules::T3 = ["Reportado", "Reported", "Reportado"];

/// Pantalla 6, Agua y etanol (MPMS 11.4.1, 11.3.3 y 11.3.4): tres modos en una pantalla.
#[component]
fn FluidsScreen(fluids: Signal<fluids::FluidsForm>, lang: Lang) -> Element {
    let c = fluids::texts(lang);
    let f = fluids.read().clone();
    let tl = fluids::temp_label(&f.t_unit);
    let bl = fluids::baro_label(&f.p_unit);
    // Escenarios 1 a 3 de 11.3.4: datos propios en una cuadrícula, siempre a 60 °F.
    let blending = blending::scenario(&f);
    let known_opts: Vec<(&'static str, String)> = blending::OPTIONS
        .iter()
        .map(|(k, t)| (*k, modules::pick(lang, t).to_string()))
        .chain([
            ("mezcla", c.known_blend.to_string()),
            ("bob", c.known_bob.to_string()),
        ])
        .collect();
    let result = f.compute();
    let pick = |value: String,
                opts: Vec<(&'static str, String)>,
                set: fn(&mut fluids::FluidsForm, String)| {
        rsx! {
            select {
                value: "{value}",
                onchange: move |e| set(&mut fluids.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    // Desplegable sin etiqueta propia (lo nombra el texto dado).
    let pick_named = |name: &'static str,
                      value: String,
                      opts: Vec<(&'static str, String)>,
                      set: fn(&mut fluids::FluidsForm, String)| {
        rsx! {
            select {
                aria_label: "{name}",
                value: "{value}",
                onchange: move |e| set(&mut fluids.write(), e.value()),
                for (k, label) in opts {
                    option { value: k, selected: k == value, "{label}" }
                }
            }
        }
    };
    let input = |value: String, set: fn(&mut fluids::FluidsForm, String)| {
        rsx! {
            input { r#type: "text", inputmode: "decimal", value: "{value}", oninput: move |e| set(&mut fluids.write(), e.value()) }
        }
    };
    // Campos con signo (temperaturas, FRA): sin teclado decimal, que en el iPhone no trae
    // el signo menos.
    let input_signed = |value: String, set: fn(&mut fluids::FluidsForm, String)| {
        rsx! {
            input { r#type: "text", value: "{value}", oninput: move |e| set(&mut fluids.write(), e.value()) }
        }
    };
    let modes = [
        ("agua", c.mode_water),
        ("etanol", c.mode_ethanol),
        ("mezcla", c.mode_blend),
    ];
    let p_opts = vec![
        ("kpa", "kPa".to_string()),
        ("psi", "psig".to_string()),
        ("bar", "bar".to_string()),
    ];
    let base_opts = vec![
        ("60F", "60 °F".to_string()),
        ("15C", "15 °C".to_string()),
        ("20C", "20 °C".to_string()),
    ];
    let t_opts = vec![("C", "°C".to_string()), ("F", "°F".to_string())];
    let cite = match f.mode.as_str() {
        "etanol" => c.cite_ethanol,
        "mezcla" => c.cite_blend,
        _ => c.cite_water,
    };
    let norm = match f.mode.as_str() {
        "etanol" => "API MPMS 11.3.3 (2019)",
        "mezcla" => "API MPMS 11.3.4 (2019)",
        _ => "API MPMS 11.4.1 (2018)",
    };
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card fluid-in",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{c.title}" }
                    // En los escenarios 1 a 3 cada corriente tiene su temperatura y su presión.
                    if blending.is_none() {
                        p { class: "hint", "{c.hint}" }
                    }
                    div { class: "seg fluid-seg", role: "group", aria_label: "{c.mode}",
                        for (key , label) in modes {
                            button {
                                r#type: "button",
                                class: if f.mode == key { "unit-btn on" } else { "unit-btn" },
                                aria_pressed: f.mode == key,
                                onclick: move |_| fluids.write().mode = key.to_string(),
                                span { "{label}" }
                            }
                        }
                    }
                    if f.mode == "agua" {
                        label { "{c.calc}"
                            {pick(f.w_calc.clone(), vec![("densidad", c.calc_density.into()), ("ctdw", c.calc_ctdw.into())], |w, v| w.w_calc = v)}
                        }
                    }
                    if f.is_ctdw() {
                        div { class: "row",
                            label { "{c.t_unit}"
                                {pick(f.t_unit.clone(), t_opts.clone(), |w, v| w.set_t_unit(v))}
                            }
                        }
                        label { "{c.t_prover} ({tl})"
                            {input_signed(f.t_prover.clone(), |w, v| w.t_prover = v)}
                        }
                        label { "{c.t_measure} ({tl})"
                            {input_signed(f.t_measure.clone(), |w, v| w.t_measure = v)}
                        }
                    } else {
                        if f.mode == "etanol" {
                            label { "{c.grade}"
                                {pick(f.grade.clone(), vec![("99", c.grade_99.into()), ("95", c.grade_95.into())], |w, v| w.grade = v)}
                            }
                        }
                        if f.mode == "mezcla" {
                            label { "{c.known}"
                                {pick(f.known.clone(), known_opts, |w, v| w.known = v)}
                            }
                        }
                        if let Some(scenario) = blending {
                            blending::BlendGrid { fluids, scenario, lang }
                        } else if f.mode == "mezcla" {
                            label { "{c.pct}"
                                {input(f.pct.clone(), |w, v| w.pct = v)}
                            }
                            if f.known != "bob" {
                                label { "{c.rho_e}"
                                    {input(f.rho_e.clone(), |w, v| w.rho_e = v)}
                                }
                                label { "{c.rho_m}"
                                    {input(f.rho_m.clone(), |w, v| w.rho_m = v)}
                                }
                                p { class: "hint", "{c.scenario_hint}" }
                            } else {
                                label { "{c.rho_bob_in}"
                                    {input(f.rho_m.clone(), |w, v| w.rho_m = v)}
                                }
                            }
                        }
                        if blending.is_none() {
                            div { class: "row",
                                label { "{c.base}"
                                    {pick(f.base.clone(), base_opts, |w, v| w.base = v)}
                                }
                                label { "{c.t_unit}"
                                    {pick(f.t_unit.clone(), t_opts, |w, v| w.set_t_unit(v))}
                                }
                            }
                            label { "{c.t} ({tl})"
                                {input_signed(f.t.clone(), |w, v| w.t = v)}
                            }
                            label { "{c.p}"
                                div { class: "unit",
                                    {input(f.p.clone(), |w, v| w.p = v)}
                                    {pick_named(lang.tr().unit, f.p_unit.clone(), p_opts, |w, v| w.p_unit = v)}
                                }
                            }
                            if f.mode == "agua" {
                                label { "{c.baro} ({bl})"
                                    {input(f.baro.clone(), |w, v| w.baro = v)}
                                }
                                p { class: "hint", "{c.baro_hint}" }
                            }
                            label { "{c.v}"
                                {input(f.v.clone(), |w, v| w.v = v)}
                            }
                            if let Some(h) = i18n::qty_hint(lang, &f.v) {
                                p { class: "hint", "{h}" }
                            }
                            p { class: "hint", "{c.v_hint}" }
                        }
                        if f.mode == "etanol" {
                            label { "{c.density}"
                                div { class: "unit",
                                    {input(f.d.clone(), |w, v| w.d = v)}
                                    {pick_named(lang.tr().unit, f.d_kind.clone(), vec![("base", c.d_base.into()), ("obs", c.d_obs.into())], |w, v| w.d_kind = v)}
                                }
                            }
                            p { class: "hint", "{c.d_hint}" }
                        }
                    }
                    FormTools {
                        lang,
                        query: fluids.read().to_query(),
                        clear_query: fluids.read().cleared().to_query(),
                        on_clear: move |_| {
                            let c = fluids.read().cleared();
                            fluids.set(c);
                        },
                    }
                }
            }
            div { class: "col res",
                section { class: "card results tank-out fluid-out",
                    h2 { "{c.results}" }
                    if f.is_empty() {
                        p { class: "hint", "{c.empty}" }
                    } else {
                        match &result {
                            Ok(fluids::FluidsResult::Water(r)) => rsx! {
                                ConvRows { lang, rows: fluids::water_rows(lang, &f, r), head: c.reported }
                                for w in r.warnings.iter() {
                                    p { class: "warn", "{fluids::water_warning_text(lang, *w)}" }
                                }
                                p { class: "cite", "{cite}" }
                                {
                                    let st = fluids::water_steps(lang, &f, r);
                                    let tsv = steps::to_tsv(lang, VERSION, norm, &fluids::fluids_inputs(lang, &f), &st);
                                    rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Ok(fluids::FluidsResult::Ctdw(r)) => rsx! {
                                ConvRows { lang, rows: fluids::ctdw_rows(lang, r), head: c.reported }
                                if r.out_of_range {
                                    p { class: "warn", "{c.w_ctdw_range}" }
                                }
                                p { class: "cite", "API MPMS 11.4.1-2018 §6.7" }
                                {
                                    let st = fluids::ctdw_steps(lang, &f, r);
                                    let tsv = steps::to_tsv(lang, VERSION, norm, &fluids::fluids_inputs(lang, &f), &st);
                                    rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Ok(fluids::FluidsResult::Ethanol(r)) => rsx! {
                                ConvRows { lang, rows: fluids::ethanol_rows(lang, &f, r), head: c.reported }
                                if r.outside_annex_e {
                                    p { class: "warn", "{c.e_annex}" }
                                }
                                p { class: "cite", "{cite}" }
                                {
                                    let st = fluids::ethanol_steps(lang, &f, r);
                                    let tsv = steps::to_tsv(lang, VERSION, norm, &fluids::fluids_inputs(lang, &f), &st);
                                    rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Ok(fluids::FluidsResult::Blend(r)) => {
                                let (props, fac) = fluids::blend_rows(lang, &f, r);
                                rsx! {
                                    h3 { "{c.props_head}" }
                                    ConvRows { lang, rows: props, head: c.reported }
                                    h3 { "{c.factors_head}" }
                                    ConvRows { lang, rows: fac, head: c.reported }
                                    for w in r.warnings.iter() {
                                        p { class: "warn", "{fluids::blend_warning_text(lang, *w)}" }
                                    }
                                    if r.scenario.is_some() {
                                        p { class: "hint", "{c.b_custody}" }
                                    }
                                    p { class: "cite", "{cite}" }
                                    {
                                        let st = fluids::blend_steps(lang, &f, r);
                                        let tsv = steps::to_tsv(lang, VERSION, norm, &fluids::fluids_inputs(lang, &f), &st);
                                        rsx! { StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv } }
                                    }
                                }
                            }
                            Ok(fluids::FluidsResult::Mix(m)) => {
                                let st = blending::steps(lang, &f, m);
                                let tsv = steps::to_tsv(lang, VERSION, norm, &blending::inputs(lang, &f, m.scenario), &st);
                                rsx! {
                                    for (head , rows) in blending::rows(lang, m) {
                                        h3 { "{head}" }
                                        ConvRows { lang, rows, head: c.reported }
                                    }
                                    for w in m.warnings.iter() {
                                        p { class: "warn", "{fluids::blend_warning_text(lang, *w)}" }
                                    }
                                    p { class: "cite", "{blending::cite(lang, m.scenario)}" }
                                    StepsPanel { lang, meta: c.steps_meta.to_string(), steps: st, tsv }
                                }
                            }
                            Err(fluids::FluidsProblem::MissingName(name)) => rsx! { p { class: "hint", "{c.missing}: {modules::pick(lang, name)}." } },
                            Err(fluids::FluidsProblem::NotPositive) => rsx! { p { class: "error", "{c.not_positive}" } },
                            Err(fluids::FluidsProblem::Blending(e)) => rsx! { p { class: "error", "{blending::problem_text(lang, e)}" } },
                            Err(fluids::FluidsProblem::Missing(k)) => rsx! { p { class: "hint", "{c.missing}: {fluids::missing_name(lang, k)}." } },
                            Err(fluids::FluidsProblem::NotANumber(s)) => rsx! { p { class: "error", "{i18n::error_text(lang, &form::FormError::NotANumber(s.clone()))}" } },
                            Err(fluids::FluidsProblem::BadValues) => rsx! { p { class: "error", "{c.bad_values}" } },
                            Err(fluids::FluidsProblem::Invalid) => rsx! { p { class: "error", "{c.invalid}" } },
                            Err(fluids::FluidsProblem::Pressure) => rsx! { p { class: "error", "{c.too_much_pressure}" } },
                            Err(fluids::FluidsProblem::WaterPressure) => rsx! { p { class: "error", "{c.water_pressure}" } },
                            Err(fluids::FluidsProblem::WaterTemperature) => rsx! { p { class: "error", "{c.water_temp}" } },
                        }
                    }
                }
            }
        }
    }
}

/// Avisos de zona ampliada (MPMS 11.1-2004 §11.1.2.3): CTL por grupo, °API a 60 °F y
/// temperatura; CPL con presión. No bloquean el cálculo.
#[component]
fn ZoneWarnings(
    lang: Lang,
    group: Group,
    rho60: f64,
    t_f: f64,
    p_psig: f64,
    #[props(default)] at_meter: bool,
) -> Element {
    let t = lang.tr();
    let api60 = api_core::mpms11_1::kgm3_to_api(rho60);
    let prefix = if at_meter {
        format!("{} ", t.at_meter_prefix)
    } else {
        String::new()
    };
    let ctl = i18n::ctl_zone_text(lang, api_core::zones::ctl_zone(group, api60, t_f));
    let cpl = api_core::zones::cpl_zone(group, api60, t_f, p_psig)
        .and_then(|z| i18n::cpl_zone_text(lang, z));
    // Tras «En el medidor:», el aviso sigue en minúscula.
    let after_prefix = |w: &str| {
        if at_meter {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        } else {
            w.to_string()
        }
    };
    let ctl = ctl.map(after_prefix);
    let cpl = cpl.map(after_prefix);
    rsx! {
        if let Some(w) = ctl {
            p { class: "warn zone", "{prefix}{w}" }
        }
        if let Some(w) = cpl {
            p { class: "warn zone", "{prefix}{w}" }
        }
    }
}

/// Botón que copia los pasos como texto con tabuladores (pega en columnas en Excel).
#[component]
fn CopyButton(lang: Lang, tsv: String) -> Element {
    let t = lang.tr();
    // Resultado de la copia junto con lo copiado: si los datos cambian, el aviso se va.
    let mut copied = use_signal(|| None::<(bool, String)>);
    let shown = copied().filter(|(_, t)| *t == tsv).map(|(ok, _)| ok);
    let tsv2 = tsv.clone();
    rsx! {
        button {
            r#type: "button",
            class: "link-btn copy-steps",
            onclick: move |_| {
                let what = tsv2.clone();
                spawn(async move {
                    let ok = puente::copy_text(&what).await;
                    copied.set(Some((ok, what)));
                });
            },
            "{t.copy_steps}"
        }
        match shown {
            Some(true) => rsx! { p { class: "hint", role: "status", "{t.copied}" } },
            Some(false) => rsx! { p { class: "error", role: "status", "{t.copy_failed}" } },
            None => rsx! {},
        }
    }
}

/// Dirección pública de la web: en Android el enlace copiado abre la misma pantalla en ella.
const PUBLIC_WEB: &str = "https://willyto3.github.io/calculadora-api/";

/// Al pie de cada formulario: «Copiar enlace» (la dirección de esta pantalla con sus datos,
/// `query` = `?…`) y «Limpiar» (borra los datos y deja las opciones). `clear_query` es el enlace
/// de los datos ya borrados: el aviso «Datos borrados» se ve mientras no se escriba nada.
#[component]
fn FormTools(
    lang: Lang,
    query: String,
    clear_query: String,
    on_clear: EventHandler<()>,
) -> Element {
    let t = lang.tr();
    // Qué pasó con el último botón, junto con el enlace de ese momento: si los datos cambian,
    // el aviso se va.
    let mut status = use_signal(|| None::<(u8, String)>);
    let shown = status().filter(|(_, q)| *q == query).map(|(s, _)| s);
    let q2 = query.clone();
    rsx! {
        div { class: "form-tools",
            button {
                r#type: "button",
                class: "link-btn",
                onclick: move |_| {
                    // En la web, la dirección donde está abierta (GitHub Pages o un servidor
                    // propio); en Android, la web pública.
                    let what = q2.clone();
                    spawn(async move {
                        let base = if android() {
                            PUBLIC_WEB.to_string()
                        } else {
                            puente::page_address().await
                        };
                        let ok = puente::copy_text(&format!("{base}{what}")).await;
                        status.set(Some((if ok { 1 } else { 2 }, what)));
                    });
                },
                "{t.copy_link}"
            }
            button {
                r#type: "button",
                class: "link-btn",
                onclick: move |_| {
                    on_clear.call(());
                    status.set(Some((3, clear_query.clone())));
                },
                "{t.clear_form}"
            }
        }
        match shown {
            Some(1) => rsx! { p { class: "hint", role: "status", "{t.link_copied}" } },
            Some(2) => rsx! { p { class: "error", role: "status", "{t.copy_failed}" } },
            Some(3) => rsx! { p { class: "hint", role: "status", "{t.cleared}" } },
            _ => rsx! {},
        }
    }
}

/// «Pasos del cálculo» con cada paso explicado y un botón que los copia con tabuladores.
#[component]
fn StepsPanel(lang: Lang, meta: String, steps: Vec<steps::Step>, tsv: String) -> Element {
    let t = lang.tr();
    rsx! {
        details { class: "steps-panel", open: OPEN_STEPS(),
            summary {
                span { class: "disc-text",
                    span { class: "disc-title", "{t.steps_summary}" }
                    span { class: "disc-meta", "{meta}" }
                }
                span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
            }
            p { class: "cite", "{t.steps_note}" }
            ol { class: "steps-list",
                for s in steps.iter() {
                    li {
                        p { class: "step-what", "{s.what}" }
                        p { class: "step-sec", "{s.section}" }
                        p { class: "step-data", "{s.data}" }
                        p { class: "step-value", "{s.value_text(lang)} {s.unit}" }
                    }
                }
            }
            CopyButton { lang, tsv }
        }
    }
}

/// Texto de una presión escrita; vacía cuenta como 0.
fn or_zero(s: &str) -> String {
    if s.trim().is_empty() {
        "0".into()
    } else {
        s.trim().to_string()
    }
}

/// "@ condición": la arroba no se lee; el lector de pantalla dice "a".
#[component]
fn AtCond(lang: Lang, cond: String) -> Element {
    let t = lang.tr();
    let text = n(lang, &cond);
    rsx! {
        span { class: "at-cond",
            span { aria_hidden: "true", "@" }
            span { class: "sr-only", "{t.at_word}" }
            " {text}"
        }
    }
}

/// Pantalla de densidad en línea o de densímetro digital: densidad medida a t y P llevada a
/// la base con MPMS 11.1-2004 Tipo 2 (§11.1.6.2) o Tipo 2M (§11.1.7.2). Sin corrección del
/// vidrio (no es un hidrómetro; ASTM D4052 §13).
#[component]
fn LineScreen(line: Signal<form::LineForm>, lang: Lang) -> Element {
    let t = lang.tr();
    let f = line.read().clone();
    // «Condición del medidor» abre sola si ya trae datos y no se cierra al borrar uno: sigue
    // abierta mientras la persona la usa.
    let mut meter_open = use_signal(|| f.has_meter());
    // Si llegan datos del medidor (un enlace, lo guardado), se abre; nunca se cierra sola.
    use_effect(move || {
        if line.read().has_meter() && !*meter_open.peek() {
            meter_open.set(true);
        }
    });
    let base = form::base_from_key(&f.base);
    let with_p = f.has_pressure();
    let res = f.compute();
    // Campo con error (aria-invalid y ligado al mensaje).
    let bad = match (&res, f.is_incomplete()) {
        (Err(e), false) => form::invalid_field(
            e,
            &[
                ("value", &f.value),
                ("t", &f.t),
                ("p", &f.p),
                ("mt", &f.mt),
                ("mp", &f.mp),
                ("vol", &f.vol),
            ],
        ),
        _ => None,
    };
    let inv = |k: &str| if bad == Some(k) { "true" } else { "false" };
    let desc = |k: &str| if bad == Some(k) { "error-linea" } else { "" };
    let unit_hint = match f.kind.as_str() {
        "api" => "°API",
        "dr" => t.rd,
        _ => "kg/m³",
    };
    let t_hint = if f.t_unit == "C" { "°C" } else { "°F" };
    let p_hint = match f.p_unit.as_str() {
        "psig" => "psig",
        "bar" => "bar",
        _ => "kPa",
    };
    let typ = t.type_word;
    let route = match (base, f.has_meter()) {
        (Base::F60, false) => format!("MPMS 11.1-2004 §11.1.6.2 ({typ} 2)"),
        (_, false) => format!("MPMS 11.1-2004 §11.1.7.2 ({typ} 2M)"),
        (Base::F60, true) => format!("MPMS 11.1-2004 §11.1.6.3 ({typ} 3)"),
        (_, true) => format!("MPMS 11.1-2004 §11.1.7.3 ({typ} 3M)"),
    };
    let table = form::table_line(&f.kind, base, form::group_from_key(&f.group), with_p);
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card vcf-in",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{t.line_title}" }
                    p { class: "hint", "{t.line_hint}" }
                    div { class: "row",
                        label { "{t.line_kind}"
                            select {
                                value: "{f.kind}",
                                onchange: move |e| {
                                    let mut w = line.write();
                                    if w.kind != e.value() {
                                        w.value.clear();
                                    }
                                    w.kind = e.value();
                                },
                                option { value: "kgm3", selected: f.kind == "kgm3", "{t.line_kind_kgm3}" }
                                option { value: "dr", selected: f.kind == "dr", "{t.line_kind_dr}" }
                                option { value: "api", selected: f.kind == "api", "{t.line_kind_api}" }
                            }
                        }
                        label { "{t.line_value} ({unit_hint})"
                            input {
                                r#type: "text",
                                inputmode: "decimal",
                                value: "{f.value}",
                                aria_invalid: inv("value"),
                                aria_describedby: desc("value"),
                                oninput: move |e| line.write().value = e.value(),
                            }
                        }
                    }
                    label { "{t.group}"
                        select {
                            value: "{f.group}",
                            onchange: move |e| line.write().group = e.value(),
                            for g in Group::ALL {
                                option { value: form::group_key(g), selected: form::group_key(g) == f.group,
                                    "{i18n::group_option(lang, g, form::table_line(&f.kind, base, g, with_p).as_deref())}"
                                }
                            }
                        }
                    }
                    div { class: "row",
                        label { "{t.line_t} ({t_hint})"
                            div { class: "unit",
                                input {
                                    r#type: "text",
                                    value: "{f.t}",
                                    aria_invalid: inv("t"),
                                    aria_describedby: desc("t"),
                                    oninput: move |e| line.write().t = e.value(),
                                }
                                select {
                                    aria_label: "{lang.tr().unit}",
                                    value: "{f.t_unit}",
                                    onchange: move |e| {
                                        // 77 °F no es 77 °C: se borran las temperaturas.
                                        let mut w = line.write();
                                        if w.t_unit != e.value() {
                                            w.t.clear();
                                            w.mt.clear();
                                        }
                                        w.t_unit = e.value();
                                    },
                                    option { value: "C", selected: f.t_unit == "C", "°C" }
                                    option { value: "F", selected: f.t_unit == "F", "°F" }
                                }
                            }
                        }
                        label { "{t.pressure}"
                            div { class: "unit",
                                input {
                                    r#type: "text",
                                    inputmode: "decimal",
                                    value: "{f.p}",
                                    aria_invalid: inv("p"),
                                    aria_describedby: desc("p"),
                                    oninput: move |e| line.write().p = e.value(),
                                }
                                select {
                                    aria_label: "{lang.tr().unit}",
                                    value: "{f.p_unit}",
                                    onchange: move |e| line.write().p_unit = e.value(),
                                    option { value: "kpa", selected: f.p_unit == "kpa", "kPa" }
                                    option { value: "psig", selected: f.p_unit == "psig", "psig" }
                                    option { value: "bar", selected: f.p_unit == "bar", "bar" }
                                }
                            }
                        }
                    }
                    p { class: "hint vp-note", "{t.vp_note}" }
                    label { "{t.to_base}"
                        select {
                            value: "{f.base}",
                            onchange: move |e| line.write().base = e.value(),
                            option { value: "15C", selected: f.base == "15C", "15 °C" }
                            option { value: "60F", selected: f.base == "60F", "60 °F" }
                            option { value: "20C", selected: f.base == "20C", "20 °C" }
                        }
                    }
                    details { class: "meter", open: meter_open(),
                        summary {
                            // La apertura la lleva la pantalla, no los datos (antes se plegaba
                            // al borrar la temperatura con el foco adentro).
                            onclick: move |e| {
                                e.prevent_default();
                                let o = meter_open();
                                meter_open.set(!o);
                            },
                            span { class: "disc-text",
                                span { class: "disc-title", "{t.meter_title}" }
                                span { class: "disc-meta", "{t.meter_meta}" }
                            }
                            span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                        }
                        p { class: "hint", "{t.meter_hint}" }
                        div { class: "row",
                            label { "{t.meter_t} ({t_hint})"
                                input {
                                    r#type: "text",
                                    value: "{f.mt}",
                                    aria_invalid: inv("mt"),
                                    aria_describedby: desc("mt"),
                                    oninput: move |e| line.write().mt = e.value(),
                                }
                            }
                            label { "{t.meter_p} ({p_hint})"
                                input {
                                    r#type: "text",
                                    inputmode: "decimal",
                                    value: "{f.mp}",
                                    aria_invalid: inv("mp"),
                                    aria_describedby: desc("mp"),
                                    oninput: move |e| line.write().mp = e.value(),
                                }
                            }
                        }
                    }
                    div { class: "row vol-row",
                        label { "{t.vol_label}"
                            input {
                                r#type: "text",
                                inputmode: "decimal",
                                value: "{f.vol}",
                                aria_invalid: inv("vol"),
                                aria_describedby: desc("vol"),
                                oninput: move |e| line.write().vol = e.value(),
                            }
                        }
                        if let Some(h) = i18n::qty_hint(lang, &f.vol) {
                            p { class: "hint", "{h}" }
                        }
                        if f.has_meter() {
                            label { "{t.vol_at_label}"
                                select {
                                    value: "{f.vol_at}",
                                    onchange: move |e| line.write().vol_at = e.value(),
                                    option { value: "densidad", selected: f.vol_at != "medidor", "{t.vol_at_density}" }
                                    option { value: "medidor", selected: f.vol_at == "medidor", "{t.vol_at_meter}" }
                                }
                            }
                        }
                    }
                    p { class: "hint", "{t.vol_hint}" }
                    FormTools {
                        lang,
                        query: line.read().to_query(),
                        clear_query: line.read().cleared().to_query(),
                        on_clear: move |_| {
                            let c = line.read().cleared();
                            line.set(c);
                        },
                    }
                }
            }
            div { class: "col res",
                if f.is_incomplete() {
                    section { class: "card results empty",
                        h2 { "{t.line_results_title}" }
                        p { class: "hint", "{t.line_empty}" }
                    }
                } else {
                    match res {
                        Ok(r) => rsx! {
                            section { class: "card results", id: "resultado-linea",
                                h2 { "{t.line_results_title}" }
                                div { class: "big-row",
                                    div { class: "big",
                                        span { class: "value", "{n(lang, form::fmt_kgm3(r.rho_base))}" }
                                        span { class: "unit-label",
                                            " kg/m³ "
                                            span { aria_hidden: "true", "@" }
                                            span { class: "sr-only", "{t.at_word}" }
                                            " {base.label()} {t.and_word} 0 psig"
                                        }
                                    }
                                }
                                dl {
                                    dt { "{t.gravity_api} 60 °F" } dd { "{n(lang, form::fmt_api(r.api60))} °API" }
                                    dt { "{t.dr60}" } dd { "{n(lang, form::fmt_dr(r.dr60))}" }
                                    if base != Base::F60 {
                                        dt { "{t.density_at} 60 °F" } dd { "{n(lang, form::fmt_kgm3(r.rho60))} kg/m³" }
                                    }
                                    dt { "{t.line_ctpl}" } dd { class: "strong", "{n(lang, form::fmt_factor(r.ctpl_rounded))}" }
                                    if let Some(m) = &r.meter {
                                        dt { "{t.meter_density}" } dd { "{n(lang, form::fmt_kgm3(m.rho))} kg/m³" }
                                        dt { "{t.meter_ctpl}" } dd { class: "strong", "{n(lang, form::fmt_factor(m.ctpl_rounded))}" }
                                    }
                                    dt { "{t.subgroup_mpms}" } dd { "{i18n::subgroup_label(lang, r.subgroup)}" }
                                }
                                match f.volumes(&r) {
                                    None => rsx! {},
                                    Some(Err(e)) => rsx! { p { class: "error", "{i18n::error_text(lang, &e)}" } },
                                    Some(Ok(v)) => {
                                        let obs = format!("{} {t_hint} {} {} {p_hint}", f.t.trim(), t.and_word, or_zero(&f.p));
                                        let met = format!("{} {t_hint} {} {} {p_hint}", f.mt.trim(), t.and_word, or_zero(&f.mp));
                                        let (other_label, other_cond) = if v.at_meter { (t.vol_density, obs) } else { (t.vol_meter, met) };
                                        rsx! {
                                            dl { class: "volumes",
                                                dt { "{t.vol_base}" }
                                                dd { class: "strong", "{n(lang, form::fmt_volume(v.at_base))} " AtCond { lang, cond: format!("{} {} 0 psig", base.label(), t.and_word) } }
                                                if let Some(o) = v.other {
                                                    dt { "{other_label}" }
                                                    dd { "{n(lang, form::fmt_volume(o))} " AtCond { lang, cond: other_cond } }
                                                }
                                            }
                                            p { class: "hint", "{t.unrounded_note}" }
                                        }
                                    }
                                }
                                // ASTM D4052 §14: densímetro digital de laboratorio, a presión
                                // atmosférica y sin condición de medidor.
                                if !with_p && !f.has_meter() {
                                    details { class: "other-densities d4052", open: OPEN_STEPS(),
                                        summary {
                                            span { class: "disc-text",
                                                span { class: "disc-title", "{t.d4052_title}" }
                                                span { class: "disc-meta", "D4052" }
                                            }
                                            span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                                        }
                                        dl {
                                            dt { "{t.d4052_test} {n(lang, f.t.trim())} {t_hint}" } dd { "{n(lang, form::fmt_sig4(r.rho_obs))} kg/m³" }
                                            dt { "{t.density_at} {base.label()}" } dd { "{n(lang, form::fmt_sig4(r.rho_base))} kg/m³" }
                                            dt { "{t.dr60}" } dd { "{n(lang, form::fmt_sig4(r.dr60))}" }
                                            dt { "{t.gravity_api} 60 °F" } dd { "{n(lang, form::fmt_api(r.api60))} °API" }
                                        }
                                        p { class: "hint", "{t.d4052_note}" }
                                    }
                                }
                                details { class: "other-densities",
                                    summary {
                                        span { class: "disc-text",
                                            span { class: "disc-title", "{t.other_densities}" }
                                            span { class: "disc-meta",
                                                match base { Base::F60 => "15 °C · 20 °C", Base::C15 => "20 °C · 60 °F", Base::C20 => "15 °C · 60 °F" }
                                            }
                                        }
                                        span { class: "chevron", aria_hidden: "true", dangerous_inner_html: CHEVRON_ICON }
                                    }
                                    dl {
                                        if base != Base::C15 {
                                            dt { "{t.density_at} 15 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho15))} kg/m³" }
                                        }
                                        if base != Base::C20 {
                                            dt { "{t.density_at} 20 °C" } dd { "{n(lang, form::fmt_kgm3(r.rho20))} kg/m³" }
                                        }
                                        if base == Base::F60 {
                                            dt { "{t.density_at} 60 °F" } dd { "{n(lang, form::fmt_kgm3(r.rho60))} kg/m³" }
                                        }
                                    }
                                }
                                ZoneWarnings { lang, group: form::group_from_key(&f.group), rho60: r.rho60, t_f: r.t_f, p_psig: r.p_psig }
                                if let Some(m) = &r.meter {
                                    ZoneWarnings { lang, group: form::group_from_key(&f.group), rho60: r.rho60, t_f: m.t_f, p_psig: m.p_psig, at_meter: true }
                                }
                                if !r.converged {
                                    p { class: "warn", "{i18n::not_converged(lang, form::group_from_key(&f.group), r.rho60)}" }
                                }
                                if [&f.p, &f.mp].iter().any(|x| form::parse_num(x).is_some_and(|x| x < 0.0)) {
                                    p { class: "warn", "{t.negative_pressure}" }
                                }
                                p { class: "cite",
                                    "{t.calc}: {route}"
                                    if let Some(tb) = &table {
                                        " · {t.table_word} {tb}"
                                    }
                                }
                                {
                                    let vols = f.volumes(&r).and_then(|x| x.ok());
                                    let st = steps::line_steps(lang, &f, &r, vols.as_ref());
                                    let unit = match f.kind.as_str() { "api" => "°API", "dr" => t.rd, _ => "kg/m³" };
                                    let mut inputs = vec![
                                        (t.line_value.to_string(), format!("{} {unit}", n(lang, f.value.trim()))),
                                        (t.line_t.to_string(), format!("{} {t_hint}", n(lang, f.t.trim()))),
                                        (t.pressure.to_string(), format!("{} {p_hint}", n(lang, or_zero(&f.p)))),
                                        (t.group.to_string(), i18n::group_label(lang, form::group_from_key(&f.group)).to_string()),
                                        (t.to_base.to_string(), base.label().to_string()),
                                    ];
                                    if f.has_meter() {
                                        inputs.push((t.meter_t.to_string(), format!("{} {t_hint}", n(lang, f.mt.trim()))));
                                        inputs.push((t.meter_p.to_string(), format!("{} {p_hint}", n(lang, or_zero(&f.mp)))));
                                    }
                                    if !f.vol.trim().is_empty() {
                                        inputs.push((t.vol_label.to_string(), n(lang, f.vol.trim())));
                                    }
                                    let tsv = steps::to_tsv(lang, VERSION, &format!("API {route}"), &inputs, &st);
                                    rsx! { StepsPanel { lang, meta: t.line_steps_meta.to_string(), steps: st, tsv } }
                                }
                            }
                        },
                        Err(e) => rsx! { section { class: "card error", id: "error-linea", "{i18n::error_text(lang, &e)}" } },
                    }
                }
            }
        }
    }
}

/// Datos de VCF para la tarjeta de «Compartir», ya escritos.
struct VcfShare {
    density: String,
    t: String,
    p: String,
    base: Base,
    vol: Option<String>,
    vol_base: Option<f64>,
    cite: String,
}

/// Tarjeta de «Compartir» de VCF: CTPL en grande, CTL, CPL y volumen a la base si lo hay, los
/// datos de entrada y la norma con su tabla.
fn vcf_card(lang: Lang, v: &form::VcfResult, d: VcfShare) -> share::Card {
    let t = lang.tr();
    let mut rows = vec![
        ("CTL".to_string(), n(lang, form::fmt_factor(v.vcf.ctl))),
        ("CPL".to_string(), n(lang, form::fmt_factor(v.vcf.cpl))),
        (
            t.density_tp.to_string(),
            format!("{} kg/m³", n(lang, form::fmt_kgm3(v.vcf.rho_tp))),
        ),
    ];
    if let Some(vb) = d.vol_base {
        rows.push((
            // Sin unidad propia: la del volumen medido (la pantalla no la pide).
            format!("{} ({}), {}", t.vol_base, d.base.label(), t.share_vol_same),
            n(lang, form::fmt_volume(vb)),
        ));
    }
    let mut inputs = vec![
        (t.base_value.to_string(), d.density),
        (t.liquid_t.to_string(), d.t),
        (t.pressure.to_string(), d.p),
        (
            t.group.to_string(),
            i18n::group_label(lang, v.group).to_string(),
        ),
        (t.to_base.to_string(), d.base.label().to_string()),
    ];
    if let Some(vol) = d.vol {
        // Sin «(opcional)»: en la imagen el volumen ya está escrito.
        let label = t.vol_label.split(" (").next().unwrap_or(t.vol_label);
        inputs.push((format!("{label}, {}", t.share_vol_own), vol));
    }
    share::Card {
        lang: lang.code().to_string(),
        title: t.nav_vcf.to_string(),
        main_label: t.vcf_results_title.to_string(),
        main_value: n(lang, form::fmt_factor(v.vcf.ctpl_rounded)),
        main_unit: "CTPL (VCF)".into(),
        rows,
        data_title: t.share_data.to_string(),
        inputs,
        cite: d.cite,
        footer: format!("Black Dog Solutions · v{VERSION}"),
    }
}

/// Pantalla VCF: lleva a la base un volumen medido a t y P (MPMS 11.1-2004 §11.1.6.1,
/// Tipo 1, y §11.1.7.1, Tipo 1M). Entra con una densidad base escrita (°API, densidad
/// relativa o kg/m³ a 60 °F, 15 °C o 20 °C) o con el resultado de Gravedad API.
#[component]
fn VcfScreen(vcf: Signal<VcfForm>, from_result: Option<FromResult>, lang: Lang) -> Element {
    let t = lang.tr();
    let mut f = vcf.read().effective(from_result.as_ref());
    // Sin resultado de Gravedad API no hay enlace: la densidad es la escrita.
    f.linked &= from_result.is_some();
    let linked = f.linked;
    let res = f.compute(from_result.as_ref());
    // Lo que muestran los campos de densidad: el resultado (enlazado) o lo escrito.
    let (kind, value, group) = match (&from_result, linked) {
        (Some(fr), true) => {
            let (k, v, g) = fr.shown();
            (k.to_string(), n(lang, v), g.to_string())
        }
        _ => (f.kind.clone(), f.value.clone(), f.group.clone()),
    };
    let base = form::base_from_key(&f.base);
    let typ = t.type_word;
    let mut cite = match base {
        Base::F60 => format!("MPMS 11.1-2004 §11.1.6.1 ({typ} 1)"),
        _ => format!("MPMS 11.1-2004 §11.1.7.1 ({typ} 1M)"),
    };
    // La tabla histórica solo si la combinación tiene una (§11.1.3.7). Las tablas son de
    // temperatura: con presión, la tabla da el CTL y el CPL sale de la norma.
    if let Some(tb) = form::table_vcf(&kind, base, form::group_from_key(&group)) {
        let with_p = form::parse_num(&f.p).is_some_and(|p| p > 0.0);
        cite = if with_p {
            format!(
                "{cite}, {} {tb} {}",
                t.table_word.to_lowercase(),
                t.table_ctl_only
            )
        } else {
            format!("{cite}, {} {tb}", t.table_word.to_lowercase())
        };
    }
    // Campo con error (aria-invalid y ligado al mensaje).
    let bad = match (&res, f.t.trim().is_empty()) {
        (Err(e), false) => form::invalid_field(
            e,
            &[("value", &value), ("t", &f.t), ("p", &f.p), ("vol", &f.vol)],
        ),
        _ => None,
    };
    let inv = |k: &str| if bad == Some(k) { "true" } else { "false" };
    let desc = |k: &str| if bad == Some(k) { "error-vcf" } else { "" };
    let fr1 = from_result.clone();
    let fr2 = from_result.clone();
    let fr3 = from_result.clone();
    // Con la densidad de Gravedad API, el enlace lleva la que se ve en pantalla.
    let linked_pair = from_result.as_ref().filter(|_| linked).map(|fr| fr.shown());
    rsx! {
        div { class: "cols",
            div { class: "col",
                section { class: "card vcf-in",
                    h2 { id: "pantalla-titulo", tabindex: "-1", "{t.sec2}" }
                    p { class: "hint", "{t.sec2_hint}" }
                    div { class: "row",
                        label { "{t.base_kind}"
                            select {
                                value: "{kind}",
                                onchange: move |e| {
                                    let mut w = vcf.write();
                                    w.unlink(fr1.as_ref(), lang);
                                    // Otra escala: el número escrito dejaría de tener sentido.
                                    if w.kind != e.value() {
                                        w.value.clear();
                                    }
                                    w.kind = e.value();
                                    // La base del volumen sigue a la densidad (tabla exacta).
                                    w.base_manual = false;
                                },
                                for (k, b) in form::BASE_KINDS {
                                    option { value: k, selected: k == kind, "{i18n::base_kind_label(lang, b)}" }
                                }
                            }
                        }
                        label { "{t.base_value}"
                            input {
                                r#type: "text",
                                inputmode: "decimal",
                                value: "{value}",
                                aria_invalid: inv("value"),
                                aria_describedby: desc("value"),
                                oninput: move |e| {
                                    let mut w = vcf.write();
                                    w.unlink(fr2.as_ref(), lang);
                                    w.value = e.value();
                                },
                            }
                        }
                    }
                    label { "{t.group}"
                        select {
                            value: "{group}",
                            onchange: move |e| {
                                let mut w = vcf.write();
                                w.unlink(fr3.as_ref(), lang);
                                w.group = e.value();
                            },
                            for g in Group::ALL {
                                option { value: form::group_key(g), selected: form::group_key(g) == group,
                                    "{i18n::group_option(lang, g, form::table_vcf(&kind, base, g).as_deref())}"
                                }
                            }
                        }
                    }
                    if linked {
                        p { class: "hint", "{t.linked_note}" }
                    } else if from_result.is_some() {
                        button {
                            r#type: "button",
                            class: "link-btn",
                            onclick: move |_| {
                                let mut w = vcf.write();
                                w.linked = true;
                                w.base_manual = false;
                            },
                            "{t.use_result}"
                        }
                    }
                    div { class: "row",
                        label { "{t.liquid_t}"
                            div { class: "unit",
                                input {
                                    r#type: "text",
                                    value: "{f.t}",
                                    aria_invalid: inv("t"),
                                    aria_describedby: desc("t"),
                                    oninput: move |e| vcf.write().t = e.value(),
                                }
                                select {
                                    aria_label: "{lang.tr().unit}",
                                    value: "{f.t_unit}",
                                    onchange: move |e| {
                                        let mut w = vcf.write();
                                        if w.t_unit != e.value() {
                                            w.t.clear();
                                        }
                                        w.t_unit = e.value();
                                    },
                                    option { value: "C", selected: f.t_unit == "C", "°C" }
                                    option { value: "F", selected: f.t_unit == "F", "°F" }
                                }
                            }
                        }
                        label { "{t.pressure}"
                            div { class: "unit",
                                input {
                                    r#type: "text",
                                    inputmode: "decimal",
                                    value: "{f.p}",
                                    aria_invalid: inv("p"),
                                    aria_describedby: desc("p"),
                                    oninput: move |e| vcf.write().p = e.value(),
                                }
                                select {
                                    aria_label: "{lang.tr().unit}",
                                    value: "{f.p_unit}",
                                    onchange: move |e| vcf.write().p_unit = e.value(),
                                    option { value: "kpa", selected: f.p_unit == "kpa", "kPa" }
                                    option { value: "psig", selected: f.p_unit == "psig", "psig" }
                                    option { value: "bar", selected: f.p_unit == "bar", "bar" }
                                }
                            }
                        }
                    }
                    p { class: "hint vp-note", "{t.vp_note}" }
                    label { "{t.to_base}"
                        select {
                            value: "{f.base}",
                            onchange: move |e| {
                                let mut w = vcf.write();
                                w.base = e.value();
                                w.base_manual = true;
                            },
                            option { value: "15C", selected: f.base == "15C", "15 °C" }
                            option { value: "60F", selected: f.base == "60F", "60 °F" }
                            option { value: "20C", selected: f.base == "20C", "20 °C" }
                        }
                    }
                    label { "{t.vol_label}"
                        input {
                            r#type: "text",
                            inputmode: "decimal",
                            value: "{f.vol}",
                            aria_invalid: inv("vol"),
                            aria_describedby: desc("vol"),
                            oninput: move |e| vcf.write().vol = e.value(),
                        }
                    }
                    if let Some(h) = i18n::qty_hint(lang, &f.vol) {
                        p { class: "hint", "{h}" }
                    }
                    p { class: "hint", "{t.vol_hint}" }
                    FormTools {
                        lang,
                        query: vcf.read().to_query(linked_pair.clone()),
                        clear_query: vcf.read().cleared().to_query(None),
                        on_clear: move |_| {
                            let c = vcf.read().cleared();
                            vcf.set(c);
                        },
                    }
                }
            }
            div { class: "col res",
                section { class: "card results", id: "resultado-vcf",
                    h2 { "{t.vcf_results_title}" }
                    if f.t.trim().is_empty() {
                        p { class: "hint", "{t.vcf_hint}" }
                    } else {
                        match res {
                            Ok(v) => rsx! {
                                dl { class: "factors",
                                    dt { "CTL" } dd { "{n(lang, form::fmt_factor(v.vcf.ctl))}" }
                                    dt { "CPL" } dd { "{n(lang, form::fmt_factor(v.vcf.cpl))}" }
                                    dt { "CTPL (VCF)" } dd { class: "strong", "{n(lang, form::fmt_factor(v.vcf.ctpl_rounded))}" }
                                }
                                {
                                    let tu = if f.t_unit == "C" { "°C" } else { "°F" };
                                    let pu = match f.p_unit.as_str() { "psig" => "psig", "bar" => "bar", _ => "kPa" };
                                    let tp = format!("{} {tu} {} {} {pu}", f.t.trim(), t.and_word, or_zero(&f.p));
                                    let vol = f.volume(&v.vcf);
                                    rsx! {
                                        dl { class: "volumes",
                                            dt { "{t.density_tp}" }
                                            dd { "{n(lang, form::fmt_kgm3(v.vcf.rho_tp))} kg/m³ " AtCond { lang, cond: tp.clone() } }
                                            dt { "{t.density_tp}" }
                                            dd { "{n(lang, form::fmt_api(api_core::mpms11_1::kgm3_to_api(v.vcf.rho_tp)))} °API " AtCond { lang, cond: tp } }
                                            if let Some(Ok(vb)) = vol {
                                                dt { "{t.vol_base}" }
                                                dd { class: "strong", "{n(lang, form::fmt_volume(vb))} " AtCond { lang, cond: format!("{} {} 0 psig", form::base_from_key(&f.base).label(), t.and_word) } }
                                            }
                                        }
                                        if let Some(Err(e)) = vol {
                                            p { class: "error", "{i18n::error_text(lang, &e)}" }
                                        }
                                        p { class: "hint", "{t.unrounded_note}" }
                                    }
                                }
                                ZoneWarnings { lang, group: v.group, rho60: v.rho60, t_f: v.vcf.t_f, p_psig: v.vcf.p_psig }
                                if !v.converged {
                                    p { class: "warn", "{i18n::not_converged(lang, v.group, v.rho60)}" }
                                }
                                if form::parse_num(&f.p).is_some_and(|x| x < 0.0) {
                                    p { class: "warn", "{t.negative_pressure}" }
                                }
                                p { class: "cite", "{t.calc}: {cite}, {t.subgroup_word} {i18n::subgroup_label(lang, v.vcf.subgroup)}. {t.vcf_rounding}" }
                                // Por ahora solo en la web (docs/decisiones.md, 27 dic).
                                if !android() {
                                    nearby::NearbyPanel {
                                        lang,
                                        form: f.clone(),
                                        from: from_result.clone(),
                                        kind: kind.clone(),
                                        value: value.clone(),
                                        result: v.clone(),
                                    }
                                }
                                if android() {
                                    {
                                        let tu = if f.t_unit == "C" { "°C" } else { "°F" };
                                        let pu = match f.p_unit.as_str() { "psig" => "psig", "bar" => "bar", _ => "kPa" };
                                        let vb = f.volume(&v.vcf).and_then(|x| x.ok());
                                        let card = vcf_card(lang, &v, VcfShare {
                                            density: format!("{} {}", n(lang, value.trim()), i18n::base_kind_label(lang, form::base_kind_from_key(&kind))),
                                            t: format!("{} {tu}", n(lang, f.t.trim())),
                                            p: format!("{} {pu}", n(lang, or_zero(&f.p))),
                                            base: form::base_from_key(&f.base),
                                            vol: (!f.vol.trim().is_empty()).then(|| n(lang, f.vol.trim())),
                                            vol_base: vb,
                                            cite: format!("API {cite}"),
                                        });
                                        rsx! { share::ShareButton { lang, card } }
                                    }
                                }
                                {
                                    let vb = f.volume(&v.vcf).and_then(|x| x.ok());
                                    let st = steps::vcf_steps(lang, &f, &v, vb);
                                    let inputs = vec![
                                        (t.liquid_t.to_string(), format!("{} {}", n(lang, f.t.trim()), if f.t_unit == "C" { "°C" } else { "°F" })),
                                        (t.pressure.to_string(), format!("{} {}", n(lang, or_zero(&f.p)), match f.p_unit.as_str() { "psig" => "psig", "bar" => "bar", _ => "kPa" })),
                                        ("ρ60".to_string(), format!("{} kg/m³", n(lang, form::fmt_raw(v.rho60)))),
                                        (t.group.to_string(), i18n::group_label(lang, v.group).to_string()),
                                        (t.to_base.to_string(), form::base_from_key(&f.base).label().to_string()),
                                    ];
                                    let tsv = steps::to_tsv(lang, VERSION, &format!("API MPMS 11.1-2004, {cite}"), &inputs, &st);
                                    rsx! { StepsPanel { lang, meta: t.vcf_steps_meta.to_string(), steps: st, tsv } }
                                }
                            },
                            Err(form::FormError::MissingBaseDensity) => rsx! { p { class: "hint", "{t.vcf_needs_base}" } },
                            Err(e) => rsx! { p { class: "error", id: "error-vcf", "{i18n::error_text(lang, &e)}" } },
                        }
                    }
                }
            }
        }
    }
}

/// Abre la pantalla de ayuda y deja una entrada en el historial, para que Atrás la cierre.
fn open_help(mut help_open: Signal<bool>, screen: Screen) {
    help_open.set(true);
    puente::open_help(screen.key());
}

/// ¿Es la app de Android? Ahí solo están activas las calculadoras de `form::ANDROID_ACTIVE`.
/// En las pruebas se puede simular con `ANDROID_TEST`.
fn android() -> bool {
    #[cfg(test)]
    if ANDROID_TEST.with(|c| c.get()) {
        return true;
    }
    cfg!(feature = "mobile")
}

#[cfg(test)]
thread_local! {
    static ANDROID_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Cambia de pantalla. El inicio es la base del historial: ir a una calculadora deja una
/// entrada encima (o reemplaza la de otra calculadora), para que el botón Atrás de Android o
/// del navegador vuelva al inicio; volver al inicio desde la app hace lo mismo que Atrás. En
/// pantalla ancha el inicio se ve como Gravedad API. Lo escrito en cada pantalla se
/// conserva: los formularios viven en `App`, no en la pantalla.
fn go_to(mut screen: Signal<Screen>, to: Screen) {
    if screen() == to || !to.active_on(android()) {
        return;
    }
    screen.set(to);
    puente::go_to(to.key());
}

/// Ícono de cada calculadora (pestañas y tarjetas del inicio).
fn screen_icon(s: Screen) -> &'static str {
    match s {
        Screen::Home => HOME_ICON,
        Screen::Api => API_ICON,
        Screen::Vcf => VCF_ICON,
        Screen::Line => LINE_ICON,
        Screen::Conv => CONV_ICON,
        Screen::Tank => TANK_ICON,
        Screen::Fluids => FLUIDS_ICON,
        Screen::Meter => METER_ICON,
        Screen::Prover => PROVER_ICON,
        Screen::Marine => MARINE_ICON,
        Screen::Stats => STATS_ICON,
        Screen::Strapping => STRAPPING_ICON,
        Screen::Recon => RECON_ICON,
        Screen::Htg => HTG_ICON,
        Screen::Truck => TRUCK_ICON,
        Screen::Evap => EVAP_ICON,
        Screen::Orifice => ORIFICE_ICON,
        Screen::Gas => GAS_ICON,
        Screen::Master => MASTER_ICON,
    }
}

/// Nombre de cada pantalla.
fn screen_name(t: &i18n::Tr, s: Screen) -> &'static str {
    match s {
        Screen::Home => t.home_btn,
        Screen::Api => t.nav_api,
        Screen::Vcf => t.nav_vcf,
        Screen::Line => t.nav_line,
        Screen::Conv => t.nav_conv,
        Screen::Tank => t.nav_tank,
        Screen::Fluids => t.nav_fluids,
        Screen::Meter => t.nav_meter,
        Screen::Prover => t.nav_prover,
        Screen::Marine => t.nav_marine,
        Screen::Stats => t.nav_stats,
        Screen::Strapping => t.nav_strapping,
        Screen::Recon => t.nav_recon,
        Screen::Htg => t.nav_htg,
        Screen::Truck => t.nav_truck,
        Screen::Evap => t.nav_evap,
        Screen::Orifice => t.nav_orifice,
        Screen::Gas => t.nav_gas,
        Screen::Master => t.nav_master,
    }
}

/// Norma de cada calculadora, en la línea bajo el título.
fn screen_norm(t: &i18n::Tr, s: Screen) -> &'static str {
    match s {
        Screen::Home | Screen::Api => "ASTM D1298 · API MPMS 11.1",
        Screen::Vcf | Screen::Line => "API MPMS 11.1",
        Screen::Conv => t.header_conv,
        Screen::Tank => "API MPMS 12.1.1",
        Screen::Fluids => t.header_fluids,
        Screen::Meter => "API MPMS 12.2",
        Screen::Prover => "API MPMS 12.2.4 · 4.9.4",
        Screen::Stats => "API MPMS 13.2 · 13.3",
        Screen::Marine => "API MPMS 17.9 · 17.4",
        Screen::Strapping => "API MPMS 2.2A",
        Screen::Recon => "API MPMS 23.1",
        Screen::Htg => "API MPMS 16.2",
        Screen::Truck => "API MPMS 18.2",
        Screen::Evap => "API MPMS 19.1",
        Screen::Orifice => "API MPMS 14.3",
        Screen::Gas => "API MPMS 14.5",
        Screen::Master => "API MPMS 12.2.5",
    }
}

/// Línea corta con la norma, debajo del nombre en las tarjetas del inicio.
fn screen_desc(t: &i18n::Tr, s: Screen) -> &'static str {
    match s {
        Screen::Home => "",
        Screen::Api => t.home_api,
        Screen::Vcf => t.home_vcf,
        Screen::Line => t.home_line,
        Screen::Conv => t.home_conv,
        Screen::Tank => t.home_tank,
        Screen::Fluids => t.home_fluids,
        Screen::Meter => t.home_meter,
        Screen::Prover => t.home_prover,
        Screen::Marine => t.home_marine,
        Screen::Stats => t.home_stats,
        Screen::Strapping => t.home_strapping,
        Screen::Recon => t.home_recon,
        Screen::Htg => t.home_htg,
        Screen::Truck => t.home_truck,
        Screen::Evap => t.home_evap,
        Screen::Orifice => t.home_orifice,
        Screen::Gas => t.home_gas,
        Screen::Master => t.home_master,
    }
}

/// Barra de navegación entre calculadoras en pantalla ancha: siempre se ven Gravedad API, VCF y
/// Densidad en línea, más la calculadora abierta; las demás están en el menú «Más» (decisión de
/// Willy, 24 dic). Queda fija arriba al bajar. En el teléfono no se muestra: allí se elige en el
/// inicio. La pestaña de Gravedad API lleva al inicio, que en pantalla ancha es esa calculadora.
/// El menú se abre con el botón, se recorre con Tab y se cierra con Escape (el foco vuelve al
/// botón), al elegir o al hacer clic fuera.
#[component]
fn NavBar(screen: Signal<Screen>, lang: Lang) -> Element {
    let t = lang.tr();
    let current = match screen() {
        Screen::Home => Screen::Api,
        s => s,
    };
    let mut open = use_signal(|| false);
    let (shown, more) = Screen::tabs(current);
    let tab = move |s: Screen, in_menu: bool| {
        let class = match (in_menu, s == current) {
            (true, _) => "more-item",
            (false, true) => "mod-tab on",
            (false, false) => "mod-tab",
        };
        if s.active_on(android()) {
            rsx! {
                button {
                    r#type: "button",
                    class,
                    aria_current: if s == current { "page" } else { "false" },
                    onclick: move |_| {
                        open.set(false);
                        if s != current {
                            go_to(screen, if s == Screen::Api { Screen::Home } else { s });
                        }
                    },
                    span { class: "mod-icon", aria_hidden: "true", dangerous_inner_html: screen_icon(s) }
                    if in_menu {
                        span { class: "more-text",
                            span { "{screen_name(t, s)}" }
                            span { class: "more-desc", "{screen_desc(t, s)}" }
                        }
                    } else {
                        span { "{screen_name(t, s)}" }
                    }
                }
            }
        } else {
            // Aún no activa (Android): se ve, se anuncia como desactivada y no abre nada.
            rsx! {
                button {
                    r#type: "button",
                    class: "{class} soon",
                    aria_disabled: "true",
                    span { class: "mod-icon", aria_hidden: "true", dangerous_inner_html: screen_icon(s) }
                    span { "{screen_name(t, s)}" }
                    span { class: "soon-badge", "{t.soon}" }
                }
            }
        }
    };
    rsx! {
        nav {
            class: "modules",
            aria_label: "{t.nav_aria}",
            onkeydown: move |e| {
                if open() && e.key() == Key::Escape {
                    open.set(false);
                    puente::focus_id("mas-btn", false);
                }
            },
            for s in shown {
                {tab(s, false)}
            }
            if !more.is_empty() {
                div { class: "more-wrap",
                    button {
                        id: "mas-btn",
                        r#type: "button",
                        class: if open() { "mod-tab more-btn open" } else { "mod-tab more-btn" },
                        aria_expanded: if open() { "true" } else { "false" },
                        aria_controls: "mas-menu",
                        onclick: move |_| open.toggle(),
                        span { "{t.nav_more}" }
                        span { class: "more-caret", aria_hidden: "true", "▾" }
                    }
                    if open() {
                        div { class: "more-shade", onclick: move |_| open.set(false) }
                        div { id: "mas-menu", class: "more-menu",
                            for s in more {
                                {tab(s, true)}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Barra del teléfono dentro de una calculadora: vuelve al inicio con un toque y dice en
/// qué calculadora se está. Queda fija arriba al bajar.
#[component]
fn PhoneBar(screen: Signal<Screen>, lang: Lang) -> Element {
    let t = lang.tr();
    let name = screen_name(t, screen());
    rsx! {
        nav { class: "phone-bar", aria_label: "{t.nav_aria}",
            button {
                r#type: "button",
                class: "home-btn",
                onclick: move |_| go_to(screen, Screen::Home),
                span { class: "mod-icon", aria_hidden: "true", dangerous_inner_html: HOME_ICON }
                span { "{t.home_btn}" }
            }
            span { class: "phone-bar-name", "{name}" }
        }
    }
}

/// Inicio del teléfono: una tarjeta por calculadora, en dos columnas, con su ícono, su
/// nombre y la norma. Crece sola al sumar calculadoras a `Screen::ALL`.
#[component]
fn HomeScreen(screen: Signal<Screen>, lang: Lang) -> Element {
    let t = lang.tr();
    rsx! {
        section { class: "home", aria_labelledby: "inicio-titulo",
            h2 { id: "inicio-titulo", tabindex: "-1", "{t.home_title}" }
            ul { class: "home-grid",
                for s in Screen::ALL {
                    li {
                        if s.active_on(android()) {
                            button {
                                r#type: "button",
                                class: "home-card",
                                onclick: move |_| go_to(screen, s),
                                span { class: "home-icon", aria_hidden: "true", dangerous_inner_html: screen_icon(s) }
                                span { class: "home-name", "{screen_name(t, s)}" }
                                span { class: "home-desc", "{screen_desc(t, s)}" }
                            }
                        } else {
                            // Aún no activa (Android): se ve inactiva, el lector la anuncia como
                            // desactivada con «Próximamente» y no abre nada.
                            button {
                                r#type: "button",
                                class: "home-card soon",
                                aria_disabled: "true",
                                span { class: "home-icon", aria_hidden: "true", dangerous_inner_html: screen_icon(s) }
                                span { class: "home-name", "{screen_name(t, s)}" }
                                span { class: "soon-badge", "{t.soon}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Pantalla de ayuda: idioma, notas del cálculo y versión. Ocupa toda la pantalla y se
/// cierra con «Volver» o con el botón Atrás del sistema.
#[component]
fn HelpScreen(lang: Signal<Lang>, theme: Signal<String>) -> Element {
    let l = lang();
    let t = l.tr();
    let current = theme();
    rsx! {
        // Es el contenido principal mientras está abierta (la app queda oculta).
        main { class: "help-screen", id: "ayuda", aria_labelledby: "ayuda-titulo",
            header { class: "help-top",
                button {
                    r#type: "button",
                    class: "back-btn",
                    onclick: move |_| {
                        puente::close_help();
                    },
                    span { aria_hidden: "true", dangerous_inner_html: BACK_ICON }
                    "{t.back}"
                }
            }
            div { class: "help-body",
                h1 { id: "ayuda-titulo", tabindex: "-1", "{t.help}" }
                // En computador el idioma y el tema están en el encabezado: aquí se ocultan.
                section { class: "card prefs",
                    h2 { "{t.language}" }
                    label { class: "sr-only", r#for: "idioma", "{t.language}" }
                    select {
                        id: "idioma",
                        value: "{l.key()}",
                        onchange: move |e| set_lang(lang, &e.value()),
                        for x in Lang::ALL {
                            option { value: x.key(), selected: x == l, "{x.name()}" }
                        }
                    }
                    p { class: "hint", "{t.language_hint}" }
                }
                section { class: "card prefs",
                    h2 { id: "tema-titulo", "{t.theme}" }
                    div { class: "seg", role: "group", aria_labelledby: "tema-titulo",
                        for (key , icon , label) in theme_options(t) {
                            button {
                                r#type: "button",
                                class: if current == key { "unit-btn on" } else { "unit-btn" },
                                aria_pressed: current == key,
                                onclick: move |_| set_theme(theme, key),
                                span { class: "seg-icon", aria_hidden: "true", dangerous_inner_html: icon }
                                span { "{label}" }
                            }
                        }
                    }
                    p { class: "hint", "{t.theme_hint}" }
                }
                // Novedades para quien usa la app (en Android, sin las calculadoras inactivas).
                section { class: "card news",
                    h2 { "{t.news_title}" }
                    ul { class: "news-list",
                        for (ver , text) in news::for_app(l, android()) {
                            li {
                                span { class: "news-ver", "v{ver}" }
                                " {text}"
                            }
                        }
                    }
                }
                section { class: "card notes",
                    h2 { "{t.about}" }
                    p { "{t.notes_assumptions}" }
                    p { if android() { "{t.notes_scope_android}" } else { "{t.notes_scope}" } }
                    p { class: "version", "Black Dog Solutions · v{VERSION}" }
                }
                section { class: "card about",
                    h2 { "{t.author_title}" }
                    p { class: "author-name", "{t.author_name}" }
                    p { class: "author-role", "{t.author_role}" }
                    p { "{t.author_text}" }
                    p { "{t.author_text2}" }
                    // Abre el navegador del teléfono (Dioxus manda los enlaces externos fuera de la app).
                    a {
                        class: "link-btn",
                        href: AUTHOR_URL,
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "{t.visit_site}"
                        span { aria_hidden: "true", dangerous_inner_html: EXTERNAL_ICON }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod guide_tests;

#[cfg(test)]
mod tests {

    use super::*;

    /// Arma las secciones con un idioma fijo, como lo haría la app al elegirlo.
    fn render_in(lang: Lang) -> String {
        #[component]
        fn In(lang: Lang) -> Element {
            let obs = use_signal(ObservedForm::default);
            let vcf = use_signal(VcfForm::default);
            let r = obs.read().compute().unwrap();
            let lang_sig = use_signal(|| lang);
            let theme = use_signal(|| "system".to_string());
            let screen = use_signal(|| Screen::Api);
            rsx! {
                ObservedSection { obs, lang }
                BaseResults { r: r.clone(), lang }
                VcfScreen {
                    vcf,
                    from_result: Some(FromResult { reading: ReadingKind::Api, r: r.clone(), group: Group::Crude }),
                    lang,
                }
                NavBar { screen, lang }
                HelpScreen { lang: lang_sig, theme }
            }
        }
        let mut dom = VirtualDom::new_with_props(In, InProps { lang });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn renders_in_english_and_portuguese() {
        let en = render_in(Lang::En);
        for s in [
            "Observed reading",
            "Initial temp.",
            "Thermometer certificate",
            "Temperature used",
            "Volume correction",
            "Crude (Table 6A)",
            "32.0",
        ] {
            assert!(en.contains(s), "falta «{s}» en inglés");
        }
        for s in [
            "Lectura observada",
            "Temperatura inicial",
            "Certificado del",
            "Supuestos",
        ] {
            assert!(
                !en.contains(s),
                "quedó «{s}» en español dentro de la versión en inglés"
            );
        }
        let pt = render_in(Lang::Pt);
        for s in [
            "Leitura observada",
            "Certificado do termômetro",
            "Petróleo (tabela 6A)",
            "Correção de volume",
            "32,0",
            "865,2 kg/m³",
        ] {
            assert!(pt.contains(s), "falta «{s}» en portugués");
        }
    }

    #[test]
    fn help_icon_and_help_screen() {
        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("class=\"help-btn\""));
        assert!(html.contains("aria-label=\"Ayuda\""));
        assert!(
            !html.contains("class=\"help-screen\""),
            "la ayuda empieza cerrada"
        );

        #[component]
        fn H() -> Element {
            let lang = use_signal(|| Lang::Es);
            let theme = use_signal(|| "system".to_string());
            rsx! { HelpScreen { lang, theme } }
        }
        let mut dom = VirtualDom::new(H);
        dom.rebuild_in_place();
        let help = dioxus_ssr::render(&dom);
        for s in [
            "Volver",
            "Idioma",
            "Tema",
            "Según el dispositivo",
            "Oscuro",
            "Notas del cálculo",
            "Supuestos",
            "Autor",
            "Willy Corzo Lubo",
            "Ingeniero químico, líder de medición y fiscalización",
            "inspección en terminal de exportación",
            "esta calculadora es una de ellas",
            "Visitar willycorzo.com",
            "href=\"https://www.willycorzo.com/\"",
            "target=\"_blank\"",
            concat!("v", env!("CARGO_PKG_VERSION")),
        ] {
            assert!(help.contains(s), "falta «{s}» en la pantalla de ayuda");
        }
    }

    /// Sin hidrómetro de vidrio el desplegable de pasos sigue, con los pasos de MPMS 11.1.
    #[test]
    fn steps_without_glass_hydrometer() {
        #[component]
        fn NoGlass(lang: Lang, kind: String) -> Element {
            let f = ObservedForm {
                kind: kind.clone(),
                value: if kind == "d15" {
                    "858.29".into()
                } else {
                    "40".into()
                },
                t: "30".into(),
                t_unit: "C".into(),
                glass: false,
                ..ObservedForm::default()
            };
            let r = f.compute().unwrap();
            rsx! { BaseResults { r, lang } }
        }
        for (lang, kind, want) in [
            (Lang::Es, "api", ["Pasos del cálculo", "Tipo 2)", "HYC"]),
            (Lang::En, "d15", ["Calculation steps", "Type 2M)", "HYC"]),
            (Lang::Pt, "api", ["Passos do cálculo", "Tipo 2)", "HYC"]),
        ] {
            let mut dom = VirtualDom::new_with_props(
                NoGlass,
                NoGlassProps {
                    lang,
                    kind: kind.into(),
                },
            );
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?}, {kind})");
            }
            assert!(!html.contains("D1298 §10, "), "no son pasos de D1298");
        }
    }

    /// El aviso de temperaturas sale debajo de ellas, en la sección de la lectura, en lugar de
    /// la nota del promedio.
    #[test]
    fn temperature_warning_sits_under_the_temperatures() {
        #[component]
        fn W() -> Element {
            let obs = use_signal(|| ObservedForm {
                t2: "77.2".into(),
                ..ObservedForm::default()
            });
            rsx! { ObservedSection { obs, lang: Lang::Es } }
        }
        let mut dom = VirtualDom::new(W);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let grid = html.find("obs-grid").unwrap();
        let warn = html.find("temps-warn").expect("falta el aviso");
        assert!(grid < warn);
        assert!(!html.contains("se usa el promedio de las dos"));
    }

    /// Cada pantalla trae «Copiar enlace» y «Limpiar» al pie de su formulario.
    #[test]
    fn every_screen_has_copy_link_and_clear() {
        #[component]
        fn All(lang: Lang) -> Element {
            let obs = use_signal(ObservedForm::default);
            let vcf = use_signal(VcfForm::default);
            let line = use_signal(form::LineForm::default);
            let conv = use_signal(conv::ConvForm::default);
            let tank = use_signal(tank::TankForm::default);
            let fluids = use_signal(fluids::FluidsForm::default);
            let meter = use_signal(meter::MeterForm::default);
            let mods = use_signal(std::collections::BTreeMap::<String, modules::ModForm>::new);
            rsx! {
                ObservedSection { obs, lang }
                VcfScreen { vcf, from_result: None, lang }
                LineScreen { line, lang }
                ConvScreen { conv, lang }
                TankScreen { tank, lang }
                FluidsScreen { fluids, lang }
                MeterScreen { meter, lang }
                for s in [
                    Screen::Prover, Screen::Marine, Screen::Stats, Screen::Strapping,
                    Screen::Recon, Screen::Htg, Screen::Truck, Screen::Evap,
                    Screen::Orifice, Screen::Gas, Screen::Master,
                ] {
                    ModuleScreen { mods, screen: s, lang }
                }
            }
        }
        for (lang, copy, clear) in [
            (Lang::Es, "Copiar enlace", "Limpiar"),
            (Lang::En, "Copy link", "Clear"),
            (Lang::Pt, "Copiar link", "Limpar"),
        ] {
            let mut dom = VirtualDom::new_with_props(All, AllProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            assert_eq!(html.matches(&format!(">{copy}<")).count(), 18, "{lang:?}");
            assert_eq!(html.matches(&format!(">{clear}<")).count(), 18, "{lang:?}");
        }
    }

    /// Pantalla de densidad en línea con el ejemplo 2 de MPMS 11.1 §11.1.7.2, en los tres
    /// idiomas: 832,4 kg/m³ a 15 °C, CTPL 0,98951 y tabla 53A (sin presión).
    #[test]
    fn line_screen_d4052_report() {
        #[component]
        fn L(lang: Lang, p: String) -> Element {
            let line = use_signal(|| form::LineForm {
                value: "823.7".into(),
                t: "26.8".into(),
                p: p.clone(),
                ..form::LineForm::default()
            });
            rsx! { LineScreen { line, lang } }
        }
        let render = |lang, p: &str| {
            let mut dom = VirtualDom::new_with_props(L, LProps { lang, p: p.into() });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let es = render(Lang::Es, "");
        for w in [
            "Para el informe de ASTM D4052 (§14)",
            "Densidad medida a 26,8 °C",
            "823,7 kg/m³",
            "832,4 kg/m³",
        ] {
            assert!(es.contains(w), "falta «{w}»");
        }
        assert!(render(Lang::En, "").contains("four significant figures"));
        // Con presión ya no es el densímetro de laboratorio.
        assert!(!render(Lang::Es, "500").contains("ASTM D4052 (§14)"));
    }

    /// Menisco raro y escala lejos de 15 °C, 60 °F y 20 °C: aviso a la vista, sin quitar el
    /// resultado. Lo usual no avisa.
    #[test]
    fn unusual_hydrometer_corrections_warn() {
        #[component]
        fn A(q: String, lang: Lang) -> Element {
            let obs = use_signal(|| form::from_query(&q).unwrap().form);
            rsx! { ObservedSection { obs, lang } }
        }
        let render = |q: &str, lang| {
            let d = form::from_query(q).unwrap();
            assert!(d.problems.is_empty() && d.form.compute().is_ok(), "{q}");
            let props = AProps { q: q.into(), lang };
            let mut dom = VirtualDom::new_with_props(A, props);
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let metric = "?tipo=d15&valor=858.29&t=25&ut=C";
        let api = "?tipo=api&valor=33.2&t=77&ut=F";
        let scale = "Escala referida a";
        let men = "Lo usual para el menisco";
        for (q, scale_on, men_on) in [
            (format!("{metric}&escala=60"), true, false),
            (format!("{metric}&escala=2000"), true, false),
            (format!("{metric}&escala=15.56"), false, false),
            (format!("{metric}&escala=20&menisco=1.4"), false, false),
            (format!("{metric}&menisco=-0.7"), false, true),
            (format!("{api}&menisco=50"), false, true),
            (format!("{api}&menisco=0.1"), false, true),
            (format!("{api}&menisco=-0.1"), false, false),
            (format!("{api}&menisco=-0.5"), false, false),
            (
                "?tipo=dr&valor=0.85&t=77&ut=F&menisco=0.07".into(),
                false,
                true,
            ),
            (
                "?tipo=dr&valor=0.85&t=77&ut=F&menisco=0.0007".into(),
                false,
                false,
            ),
        ] {
            let html = render(&q, Lang::Es);
            assert_eq!(html.contains(scale), scale_on, "{q}");
            assert_eq!(html.contains(men), men_on, "{q}");
        }
        let en = render(&format!("{api}&menisco=50"), Lang::En);
        assert!(en.contains("−0.1 °API: check the sign"));
        assert!(
            render(&format!("{metric}&escala=60"), Lang::Pt).contains("Escala referida a 60 °C")
        );
    }

    /// Sin converger: junto a una frontera de subgrupo el resultado sirve (§11.1.6.2 paso 6) y en
    /// el límite que imprime §11.1.2.3 se dice que es el límite; ninguno pide «revisar los datos».
    #[test]
    fn not_converged_says_why() {
        #[component]
        fn L(q: String) -> Element {
            let line = use_signal(|| form::line_from_query(&q).form);
            let vcf = use_signal(|| form::vcf_from_query(&q).form);
            rsx! {
                if q.contains("linea") {
                    LineScreen { line, lang: Lang::Es }
                } else {
                    VcfScreen { vcf, from_result: None, lang: Lang::Es }
                }
            }
        }
        let render = |q: &str| {
            let mut dom = VirtualDom::new_with_props(L, LProps { q: q.into() });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let edge = render(
            "?pantalla=linea&tipo=kgm3&valor=784.6127299442651&t=86&ut=F&p=1500&up=psig&grupo=producto&base=60F",
        );
        assert!(edge.contains("junto a la frontera entre dos subgrupos"));
        assert!(edge.contains("sin llegar al criterio de convergencia"));
        let limit = render("?pantalla=vcf&d20=606.12&t=15&ut=C");
        assert!(limit.contains("a 60 °F se toma 610,6 kg/m³"), "{limit}");
        assert!(!limit.contains("frontera"));
    }

    #[test]
    fn api_screen_scale_reference_eq10() {
        let d = form::from_query("?tipo=d15&valor=858.29&t=25&ut=C&escala=20").unwrap();
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        let r = d.form.compute().unwrap();
        let s = r.d1298.as_ref().unwrap();
        assert!(
            (s.scale_corrected.unwrap() - 858.29 / (1.0 - (23e-6 * 5.0 - 2e-8 * 25.0))).abs()
                < 1e-9
        );
        #[component]
        fn A(q: String) -> Element {
            let obs = use_signal(|| form::from_query(&q).unwrap().form);
            rsx! { ObservedSection { obs, lang: Lang::Es } }
        }
        let mut dom = VirtualDom::new_with_props(
            A,
            AProps {
                q: "?tipo=d15&valor=858.29&t=25&ut=C&escala=20".into(),
            },
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Referencia de la escala del hidrómetro"));
        // Con °API no se ofrece.
        let mut dom = VirtualDom::new_with_props(
            A,
            AProps {
                q: "?tipo=api&valor=33.2&t=77".into(),
            },
        );
        dom.rebuild_in_place();
        assert!(!dioxus_ssr::render(&dom).contains("Referencia de la escala"));
    }

    #[test]
    fn line_screen_renders_example() {
        #[component]
        fn L(lang: Lang) -> Element {
            let line = use_signal(|| form::LineForm {
                value: "823.7".into(),
                t: "26.8".into(),
                ..form::LineForm::default()
            });
            rsx! { LineScreen { line, lang } }
        }
        for (lang, want) in [
            (
                Lang::Es,
                [
                    "832,4",
                    "0,98951",
                    "Crudo (tabla 53A)",
                    "Tabla 53A",
                    "D4052",
                ],
            ),
            (
                Lang::En,
                [
                    "832.4",
                    "0.98951",
                    "Crude (Table 53A)",
                    "Table 53A",
                    "D4052",
                ],
            ),
            (
                Lang::Pt,
                [
                    "832,4",
                    "0,98951",
                    "Petróleo (tabela 53A)",
                    "Tabela 53A",
                    "D4052",
                ],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(L, LProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?})");
            }
        }
    }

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
        assert!(html.contains("32,0"), "falta 32,0 °API en:\n{html}");
        // Condición del resultado: «@ 60 °F» a la vista y «a 60 °F» para el lector de pantalla.
        assert!(
            html.contains(
                "<span aria-hidden=\"true\">@</span><span class=\"sr-only\">a</span> 60 °F"
            ),
            "falta @ 60 °F"
        );
        assert!(html.contains("0,8657"));
        // Abre en Gravedad API: la barra lleva a VCF, que no se dibuja hasta elegirla.
        assert!(!html.contains("CTPL (VCF)"));
        assert!(html.contains("aria-current=\"page\""));
        assert!(html.contains("Volumen (VCF)"));
        assert!(html.contains("Otras densidades"));
        // Envío del resultado a VCF y tabla de MPMS 11.1 del cálculo; sin casilla de vidrio.
        assert!(html.contains("Calcular VCF con este resultado"));
        assert!(html.contains("Crudo (tabla 5A)"));
        assert!(html.contains("Tabla 5A, como en MPMS 11.1-2004"));
        assert!(!html.contains("type=\"checkbox\""));
        assert!(html.contains("Certificado del termómetro"));
        assert!(html.contains("Temperatura usada"));
        assert!(html.contains("Logo Calculadora API"), "falta el logo");
        assert!(html.contains("menisco y/o certificados"));
        let tipo = html.find("Tipo de lectura").expect("falta tipo");
        let grupo = html.find("Grupo de producto").expect("falta grupo");
        let lectura = html.find("g-read").expect("falta la cuadrícula");
        assert!(
            tipo < grupo && grupo < lectura,
            "orden: tipo, grupo, lectura"
        );
        let d1298 = html.find("ASTM D1298").expect("falta D1298");
        let mpms = html.find(" · API MPMS 11.1").expect("falta MPMS 11.1");
        assert!(d1298 < mpms, "D1298 debe ir antes que MPMS 11.1");
    }

    /// Densidad en línea con la condición del medidor (§11.1.7.3 ej. 2) y la nota de presión
    /// de vapor (§11.1.3.4), en los tres idiomas.
    #[test]
    fn conversions_screen() {
        #[component]
        fn C(lang: Lang) -> Element {
            let conv = use_signal(|| conv::ConvForm {
                t: "14.9".into(),
                t_unit: "C".into(),
                p: "1600".into(),
                d: "17.785".into(),
                a: "500".into(),
                md: "58.61".into(),
                group: "producto".into(),
                q: "361901".into(),
                ..conv::ConvForm::default()
            });
            rsx! { ConvScreen { conv, lang } }
        }
        for (lang, want) in [
            (
                Lang::Es,
                [
                    "Conversiones",
                    "58,8266",
                    "946,9",
                    "900,0",
                    "Fuera de 0 a 1500 psig",
                    "En la escala IPTS-68",
                    "4 decimales (§11.1.5.2)",
                    "Masa y volumen (MPMS 11.5)",
                    "Productos (tabla 6B)",
                    "42783,4818",
                    "0,1303138590",
                ],
            ),
            (
                Lang::En,
                [
                    "Conversions",
                    "58.8266",
                    "946.9",
                    "900.0",
                    "Outside 0 to 1500 psig",
                    "On the IPTS-68 scale",
                    "4 decimals (§11.1.5.2)",
                    "Mass and volume (MPMS 11.5)",
                    "Products (Table 6B)",
                    "42783.4818",
                    "0.1303138590",
                ],
            ),
            (
                Lang::Pt,
                [
                    "Conversões",
                    "58,8266",
                    "946,9",
                    "900,0",
                    "Fora de 0 a 1500 psig",
                    "Na escala IPTS-68",
                    "4 decimais (§11.1.5.2)",
                    "Massa e volume (MPMS 11.5)",
                    "Produtos (tabela 6B)",
                    "42783,4818",
                    "0,1303138590",
                ],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(C, CProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?})");
            }
        }
    }

    #[test]
    fn steps_panels_explain_each_step() {
        #[component]
        fn V(lang: Lang) -> Element {
            let vcf = use_signal(|| VcfForm {
                linked: false,
                kind: "d15".into(),
                value: "772.3".into(),
                t: "-32.8".into(),
                p: "24.6".into(),
                p_unit: "bar".into(),
                vol: "9885".into(),
                ..VcfForm::default()
            });
            let line = use_signal(|| form::LineForm {
                value: "823.7".into(),
                t: "26.8".into(),
                p: "-5".into(),
                ..form::LineForm::default()
            });
            rsx! {
                VcfScreen { vcf, from_result: None, lang }
                LineScreen { line, lang }
            }
        }
        for (lang, want) in [
            (
                Lang::Es,
                [
                    "Copiar pasos",
                    "Coeficiente de expansión térmica a 60 °F (α60)",
                    "MPMS 11.1 §11.1.7.1, paso 3 (§11.1.6.1 paso 4)",
                    "0,000572529607",
                    "por iteración",
                    "0,989507855128",
                ],
            ),
            (
                Lang::En,
                [
                    "Copy steps",
                    "Thermal expansion coefficient at 60 °F (α60)",
                    "MPMS 11.1 §11.1.7.1, step 3 (§11.1.6.1 step 4)",
                    "0.000572529607",
                    "by iteration",
                    "0.989507855128",
                ],
            ),
            (
                Lang::Pt,
                [
                    "Copiar passos",
                    "Coeficiente de expansão térmica a 60 °F (α60)",
                    "MPMS 11.1 §11.1.7.1, passo 3 (§11.1.6.1 passo 4)",
                    "0,000572529607",
                    "por iteração",
                    "0,989507855128",
                ],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(V, VProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?})");
            }
        }
    }

    #[test]
    fn zone_warnings_on_screens() {
        // 70 °API a 175 °F: franja de extensión de 1980 (§11.1.2.3); 30 °API a 60 °F: datos.
        #[component]
        fn V(lang: Lang, api: String, t: String, p: String) -> Element {
            let vcf = use_signal(|| VcfForm {
                linked: false,
                kind: "api".into(),
                value: api.clone(),
                t: t.clone(),
                t_unit: "F".into(),
                p: p.clone(),
                p_unit: "psig".into(),
                base: "60F".into(),
                ..VcfForm::default()
            });
            rsx! { VcfScreen { vcf, from_result: None, lang } }
        }
        let render = |lang, api: &str, t: &str, p: &str| {
            let mut dom = VirtualDom::new_with_props(
                V,
                VProps {
                    lang,
                    api: api.into(),
                    t: t.into(),
                    p: p.into(),
                },
            );
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        assert!(render(Lang::Es, "70", "175", "0").contains("extensión de 1980"));
        assert!(render(Lang::En, "70", "175", "0").contains("1980 extension"));
        assert!(render(Lang::Pt, "30", "-10", "0").contains("extensão de 2000"));
        let ok = render(Lang::Es, "30", "60", "0");
        assert!(!ok.contains("warn zone"), "sin aviso dentro de los datos");
        let cpl = render(Lang::Es, "30", "100", "800");
        assert!(cpl.contains("CPL es extrapolado") && !cpl.contains("CTL sale"));
        // Presión negativa: se toma como 0 y se avisa.
        assert!(render(Lang::Es, "30", "60", "-5").contains("se toma como 0"));
        assert!(!ok.contains("se toma como 0"));

        // Densidad en línea, en el medidor (lubricante con presión).
        #[component]
        fn L(lang: Lang) -> Element {
            let line = use_signal(|| form::LineForm {
                kind: "api".into(),
                value: "20".into(),
                t: "100".into(),
                t_unit: "F".into(),
                p_unit: "psig".into(),
                group: "lubricante".into(),
                base: "60F".into(),
                mt: "200".into(),
                mp: "50".into(),
                ..form::LineForm::default()
            });
            rsx! { LineScreen { line, lang } }
        }
        let mut dom = VirtualDom::new_with_props(L, LProps { lang: Lang::Es });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains("En el medidor: esta densidad"),
            "aviso del medidor"
        );
        assert!(
            html.contains("En el medidor: los lubricantes no entraron"),
            "aviso de CPL en lubricantes"
        );
    }

    #[test]
    fn screens_show_volumes_with_conditions() {
        // §11.1.7.3 ej. 2 con su volumen observado, y §11.1.7.1 ej. 1 en VCF.
        #[component]
        fn L(lang: Lang) -> Element {
            let line = use_signal(|| form::LineForm {
                value: "758.7".into(),
                t: "-40".into(),
                p: "2.15".into(),
                p_unit: "bar".into(),
                mt: "90".into(),
                mp: "24.35".into(),
                vol: "1000".into(),
                ..form::LineForm::default()
            });
            let vcf = use_signal(|| VcfForm {
                linked: false,
                kind: "d15".into(),
                value: "772.3".into(),
                t: "-32.8".into(),
                p: "24.6".into(),
                p_unit: "bar".into(),
                vol: "9885".into(),
                ..VcfForm::default()
            });
            rsx! {
                LineScreen { line, lang }
                VcfScreen { vcf, from_result: None, lang }
            }
        }
        for (lang, want) in [
            (
                Lang::Es,
                [
                    "1065,255",
                    "1167,511",
                    "90 °C y 24,35 bar",
                    "10380,758",
                    "811,0",
                    "-32,8 °C y 24,6 bar",
                    "sin redondear",
                ],
            ),
            (
                Lang::En,
                [
                    "1065.255",
                    "1167.511",
                    "90 °C and 24.35 bar",
                    "10380.758",
                    "811.0",
                    "-32.8 °C and 24.6 bar",
                    "unrounded",
                ],
            ),
            (
                Lang::Pt,
                [
                    "1065,255",
                    "1167,511",
                    "90 °C e 24,35 bar",
                    "10380,758",
                    "811,0",
                    "-32,8 °C e 24,6 bar",
                    "sem arredondar",
                ],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(L, LProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?})");
            }
        }
    }

    #[test]
    fn line_screen_with_meter_condition() {
        #[component]
        fn L(lang: Lang) -> Element {
            let line = use_signal(|| form::LineForm {
                value: "758.7".into(),
                t: "-40".into(),
                p: "2.15".into(),
                p_unit: "bar".into(),
                mt: "90".into(),
                mp: "24.35".into(),
                ..form::LineForm::default()
            });
            rsx! { LineScreen { line, lang } }
        }
        for (lang, want) in [
            (
                Lang::Es,
                [
                    "649,8",
                    "0,91242",
                    "§11.1.7.3 (Tipo 3M)",
                    "Condición del medidor",
                    "y 0 psig",
                    "§11.1.3.4",
                ],
            ),
            (
                Lang::En,
                [
                    "649.8",
                    "0.91242",
                    "§11.1.7.3 (Type 3M)",
                    "Meter condition",
                    "and 0 psig",
                    "§11.1.3.4",
                ],
            ),
            (
                Lang::Pt,
                [
                    "649,8",
                    "0,91242",
                    "§11.1.7.3 (Tipo 3M)",
                    "Condição do medidor",
                    "e 0 psig",
                    "§11.1.3.4",
                ],
            ),
        ] {
            let mut dom = VirtualDom::new_with_props(L, LProps { lang });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            for w in want {
                assert!(html.contains(w), "falta «{w}» ({lang:?})");
            }
            assert!(
                html.contains("<details class=\"meter\" open"),
                "el medidor debe abrirse con datos"
            );
            // Con presión no hay tabla: el grupo va sin paréntesis de familia.
            for fam in ["tablas A", "Tables A", "tabelas A"] {
                assert!(!html.contains(fam), "quedó «{fam}» ({lang:?})");
            }
        }
    }

    /// La app abre en el inicio: en el teléfono se ven las cuatro tarjetas y, en pantalla
    /// ancha (el CSS lo decide), Gravedad API con su pestaña activa.
    #[test]
    fn app_opens_at_home() {
        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("class=\"app at-home\""));
        assert!(html.contains("id=\"inicio-titulo\""));
        assert!(html.contains("Elige el cálculo"));
        assert_eq!(
            html.matches("class=\"home-card\"").count(),
            Screen::ALL.len()
        );
        for s in [
            "Lectura de hidrómetro, ASTM D1298",
            "MPMS 11.1, Tipos 1 y 1M",
            "MPMS 11.1, Tipos 2, 2M, 3 y 3M",
            "Unidades, IPTS-68 y masa, MPMS 11.1 y 11.5",
        ] {
            assert!(html.contains(s), "falta la tarjeta «{s}»");
        }
        // Detrás del inicio está Gravedad API, que es lo que se ve en pantalla ancha.
        assert!(html.contains("class=\"home-api\""));
        assert!(html.contains("id=\"pantalla-titulo\""));
        assert!(html.contains("class=\"mod-tab on\""));
        // En el inicio no hay botón para volver al inicio.
        assert!(!html.contains("class=\"phone-bar\""));
    }

    #[test]
    fn home_screen_and_phone_bar_in_three_languages() {
        #[component]
        fn In(lang: Lang, at: Screen) -> Element {
            let screen = use_signal(|| at);
            rsx! {
                HomeScreen { screen, lang }
                PhoneBar { screen, lang }
            }
        }
        let render = |lang, at| {
            let mut dom = VirtualDom::new_with_props(In, InProps { lang, at });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let es = render(Lang::Es, Screen::Vcf);
        assert!(es.contains("class=\"home-btn\""));
        assert!(es.contains(">Inicio<"));
        assert!(es.contains("class=\"phone-bar-name\">Volumen (VCF)<"));
        let en = render(Lang::En, Screen::Line);
        for s in [
            "Choose a calculation",
            ">Home<",
            "Hydrometer reading, ASTM D1298",
            "MPMS 11.1, Types 2, 2M, 3 and 3M",
            "Units, IPTS-68 and mass, MPMS 11.1 and 11.5",
        ] {
            assert!(en.contains(s), "falta «{s}» en inglés");
        }
        let pt = render(Lang::Pt, Screen::Conv);
        for s in [
            "Escolha o cálculo",
            ">Início<",
            "Leitura de densímetro, ASTM D1298",
            "MPMS 11.1, Tipos 1 e 1M",
            "class=\"phone-bar-name\">Conversões<",
        ] {
            assert!(pt.contains(s), "falta «{s}» en portugués");
        }
        let tank = render(Lang::En, Screen::Tank);
        assert!(tank.contains("Land tank, MPMS 12.1.1"));
        assert!(tank.contains("class=\"phone-bar-name\">Tank<"));
        let fl = render(Lang::Es, Screen::Fluids);
        assert!(fl.contains("Densidad y CTPL, MPMS 11.4.1, 11.3.3 y 11.3.4"));
        assert!(fl.contains("class=\"phone-bar-name\">Agua y etanol<"));
        let me = render(Lang::Pt, Screen::Meter);
        assert!(me.contains("Tíquete e repetibilidade, MPMS 12.2"));
        assert!(me.contains("class=\"phone-bar-name\">Medidor<"));
    }

    /// Agua y etanol: ejemplos de 11.4.1 §8.1, 11.3.3 Anexo E y 11.3.4 §6.5 en tres idiomas.
    #[test]
    /// Lo guardado puede venir de otra versión con claves que ya no existen en los
    /// desplegables: ninguna pantalla debe romperse por eso.
    fn saved_garbage_does_not_break_any_screen() {
        fn garbage<T: serde::Serialize>(f: &T) -> serde_json::Value {
            let mut v = serde_json::to_value(f).unwrap();
            if let serde_json::Value::Object(m) = &mut v {
                for x in m.values_mut() {
                    if x.is_string() {
                        *x = "zzz".into();
                    }
                }
            }
            v
        }
        let json = serde_json::json!({
            "api": garbage(&ObservedForm::default()),
            "vcf": garbage(&VcfForm::default()),
            "linea": garbage(&form::LineForm::default()),
            "conversiones": garbage(&conv::ConvForm::default()),
            "tanque": garbage(&tank::TankForm::default()),
            "agua-etanol": garbage(&fluids::FluidsForm::default()),
            "medidor": garbage(&meter::MeterForm::default()),
        })
        .to_string();
        let s = store::load(&json);
        assert!(s.api.is_some() && s.tank.is_some() && s.fluids.is_some());

        #[component]
        fn All(json: String) -> Element {
            let s = store::load(&json);
            let obs = use_signal(|| s.api.clone().unwrap());
            let vcf = use_signal(|| s.vcf.clone().unwrap());
            let line = use_signal(|| s.line.clone().unwrap());
            let conv = use_signal(|| s.conv.clone().unwrap());
            let tank = use_signal(|| s.tank.clone().unwrap());
            let fluids = use_signal(|| s.fluids.clone().unwrap());
            let meter = use_signal(|| s.meter.clone().unwrap());
            let _ = obs.read().compute();
            rsx! {
                ObservedSection { obs, lang: Lang::Es }
                VcfScreen { vcf, from_result: None, lang: Lang::Es }
                LineScreen { line, lang: Lang::Es }
                ConvScreen { conv, lang: Lang::Es }
                TankScreen { tank, lang: Lang::Es }
                FluidsScreen { fluids, lang: Lang::Es }
                MeterScreen { meter, lang: Lang::Es }
            }
        }
        let mut dom = VirtualDom::new_with_props(All, AllProps { json });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Agua y etanol"));
        assert!(html.contains("Tiquete de medidor"));
    }

    /// Pantallas descritas por datos: cada una se dibuja con el ejemplo de su norma calculado.
    #[test]
    fn copied_steps_of_api_gravity_carry_the_inputs() {
        let d = form::from_query("?tipo=api&valor=33.2&t=77&ut=F").unwrap();
        let v = observed_inputs(Lang::Es, &d.form);
        assert!(v.iter().any(|(_, x)| x == "33,2 °API"), "{v:?}");
        assert!(v.iter().any(|(_, x)| x == "77 °F"), "{v:?}");
        assert!(v.iter().any(|(k, _)| k == Lang::Es.tr().group));
    }

    #[test]
    fn module_screens_show_their_examples() {
        #[component]
        fn One(screen: Screen, query: String, lang: Lang) -> Element {
            let spec = modules::spec(screen).unwrap();
            let (f, _) = spec.parse_query(&query);
            let mut m = std::collections::BTreeMap::new();
            m.insert(screen.key().to_string(), f);
            let mods = use_signal(|| m);
            rsx! { ModuleScreen { mods, screen, lang } }
        }
        for (screen, query, lang, want) in modules::EXAMPLES {
            let mut dom = VirtualDom::new_with_props(
                One,
                OneProps {
                    screen: *screen,
                    query: query.to_string(),
                    lang: *lang,
                },
            );
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            assert!(html.contains(want), "{screen:?} {lang:?}: falta «{want}»");
            // Con resultado, la pantalla trae sus pasos y «Copiar pasos».
            assert!(
                html.contains(lang.tr().steps_summary),
                "{screen:?} {lang:?}: faltan los pasos"
            );
        }
    }

    /// Medidor con el ejemplo D.1 y la Tabla F.2 de MPMS 12.2, en tres idiomas.
    #[test]
    fn meter_screen_examples() {
        #[component]
        fn In(lang: Lang, q: String) -> Element {
            let meter = use_signal(|| meter::meter_from_query(&q).0);
            rsx! { MeterScreen { meter, lang } }
        }
        let render = |lang, q: &str| {
            let mut dom = VirtualDom::new_with_props(
                In,
                InProps {
                    lang,
                    q: q.to_string(),
                },
            );
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let f2 = "&corridas=0.99321%200.99330%200.99337%200.99343%200.99319";
        let es = render(Lang::Es, &format!("{}{f2}", meter::tests::D1));
        for s in [
            "Tiquete de medidor",
            "0,994062",
            "1,000783",
            "15793,202",
            "15761,616",
            "849,139",
            "0,024",
            "0,9933",
            "MPMS 12.2 Ec. 13 (§10.5) y Tabla 8",
        ] {
            assert!(es.contains(s), "falta «{s}» en español");
        }
        let en = render(Lang::En, meter::tests::D1);
        assert!(en.contains("Meter ticket") && en.contains("31.586"));
        let pt = render(Lang::Pt, "");
        assert!(pt.contains("Escreva o volume indicado, a densidade e a temperatura."));
        // Avisos: S&W de más de 3 %, corridas de una prueba y un coeficiente sin su ×10⁻⁶.
        let wet = render(
            Lang::Es,
            "?iv=100000&d=35&t=80&sw=12&corridas=1;1.0001;1.0005",
        );
        assert!(wet.contains("§10.5 y Anexo C") && wet.contains("0,02 % (Anexo G)"));
        // Prueba con un tanque: las unidades en los rótulos, sin presión ni pared.
        let tank =
            "?base=15C&prueba=run&probador=tanque&bpv=1&nkf=100&pulsos=100&tp=20&tm=20&dp=850";
        let html = render(Lang::Es, tank);
        for s in [
            "pulsos/m³",
            "kg/m³ @ 15 °C",
            "×10⁻⁶ /°C",
            "SRu − SRl",
            "CPLp",
        ] {
            assert!(html.contains(s), "falta «{s}»");
        }
        assert!(!html.contains("Presión en el probador") && !html.contains("Espesor de pared"));
        let html = render(Lang::Es, &format!("{tank}&gl=0.0000062"));
        assert!(html.contains("escribe 6,2, no 0,0000062"));
        assert!(!html.contains("el cierre debe ser mayor"));
    }

    #[test]
    fn fluids_screen_examples() {
        #[component]
        fn In(lang: Lang, q: String) -> Element {
            let fluids = use_signal(|| fluids::fluids_from_query(&q).0);
            rsx! { FluidsScreen { fluids, lang } }
        }
        let render = |lang, q: &str| {
            let mut dom = VirtualDom::new_with_props(
                In,
                InProps {
                    lang,
                    q: q.to_string(),
                },
            );
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let es = render(
            Lang::Es,
            "?modo=agua&base=60F&t=78&ut=F&p=284&up=psi&baro=13.696",
        );
        for s in [
            "Agua y etanol",
            "996,903",
            "0,997885",
            "1,000880",
            "0,998763",
            "997,780",
            "MPMS 11.4.1 Ec. 1 (§6.2)",
        ] {
            assert!(es.contains(s), "falta «{s}» en español");
        }
        let en = render(
            Lang::En,
            "?modo=etanol&base=60F&t=85&ut=F&p=1500&up=psi&v=10000",
        );
        for s in [
            "Water and ethanol",
            "0.98496",
            "0.99623",
            "MPMS 11.3.3 Annex E",
        ] {
            assert!(en.contains(s), "falta «{s}» en inglés");
        }
        let pt = render(
            Lang::Pt,
            "?modo=mezcla&base=60F&t=53&ut=F&p=75&up=psi&v=99.613&pct=10&de=788&dm=753",
        );
        for s in [
            "Mistura com gasolina",
            "750,360",
            "100,163",
            "Iteração 1",
            "transferência de custódia",
        ] {
            assert!(pt.contains(s), "falta «{s}» en portugués");
        }
        // Escenarios 1 a 3 de 11.3.4 (§6.2 a §6.4): cuadrícula, resultado y pasos.
        for (lang, q, words) in [
            (
                Lang::Es,
                blending::tests::SC1,
                ["Volumen de gasolina base", "49,116", "§6.2 (escenario 1)"],
            ),
            (
                Lang::En,
                blending::tests::SC2,
                ["calculated", "50.817", "§6.3.2 steps 3 to 11"],
            ),
            (
                Lang::Pt,
                blending::tests::SC3,
                [
                    "Densidade da mistura a t e P",
                    "781,000",
                    "§6.4.2 passos 3 a 15",
                ],
            ),
        ] {
            let html = render(lang, q);
            for w in words {
                assert!(html.contains(w), "falta «{w}» en {q}");
            }
            // La base se queda en 60 °F: no se ofrece otra.
            assert!(!html.contains(">15 °C<"), "{q}");
        }
        let ctdw = render(Lang::Es, "?modo=agua&calc=ctdw&tp=19&tm=18.4");
        assert!(ctdw.contains("1,000116"));
        assert!(render(Lang::Es, "").contains("Escribe los datos para ver el resultado."));
    }

    /// Tanque con el ejemplo A.3 de MPMS 12.1.1: cantidades, pasos y textos en tres idiomas.
    #[test]
    fn tank_screen_example_a3() {
        #[component]
        fn In(lang: Lang, q: String) -> Element {
            let tank = use_signal(|| tank::tank_from_query(&q).0);
            rsx! { TankScreen { tank, lang } }
        }
        let render = |lang, q: &str| {
            let mut dom = VirtualDom::new_with_props(
                In,
                InProps {
                    lang,
                    q: q.to_string(),
                },
            );
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let q = "?tov=435218.32&fw=154.37&d=33.7&tl=88.3&ta=71&techo=fra&fra=37.89&sw=0.12";
        let es = render(Lang::Es, q);
        for s in [
            "Tanque en tierra",
            "Crudo (tabla 6A)",
            "1,00032",
            "0,98676",
            "429478,47",
            "428963,09",
            "57365,235",
            "Pasos del cálculo",
            "MPMS 12.1.1 Ec. 3 (§9.2.3.2)",
        ] {
            assert!(es.contains(s), "falta «{s}» en español");
        }
        let en = render(Lang::En, &format!("{q}&masa=vacio"));
        for s in [
            "Land tank",
            "Mass in vacuo (NSM)",
            "57438.158",
            "Density in vacuo (LT/bbl)",
        ] {
            assert!(en.contains(s), "falta «{s}» en inglés");
        }
        let pt = render(Lang::Pt, "?base=20C&tov=5000&d=852&tl=31.3&ctsh=no&ton=mt");
        for s in [
            "Tanque em terra",
            "tabela 60A",
            "20 °C (m³)",
            "a 20 °C usa-se a mesma massa",
        ] {
            assert!(pt.contains(s), "falta «{s}» en portugués");
        }
        let empty = render(Lang::Es, "");
        assert!(empty.contains("Escribe el TOV, la densidad y la temperatura"));
    }

    /// «Compartir» de Gravedad API con el ejemplo de 33,2 °API a 77 °F (32,0 °API a 60 °F).
    #[test]
    fn share_card_of_api_gravity() {
        let d = form::from_query("?tipo=api&valor=33.2&t=77&ut=F").unwrap();
        let r = d.form.compute().unwrap();
        let inputs = observed_inputs(Lang::Es, &d.form);
        let c = api_card(
            Lang::Es,
            &r,
            &inputs,
            "D1298-24 §10.4 + MPMS 11.1-2004 §11.1.6.2",
            "5A",
        );
        assert_eq!(c.main_value, "32,0");
        assert_eq!(c.main_unit, "°API @ 60 °F");
        assert_eq!(c.title, "Gravedad API");
        assert!(c.rows.iter().any(|(_, v)| v == "0,8657"), "{:?}", c.rows);
        assert!(c.inputs.iter().any(|(_, v)| v == "33,2 °API"));
        assert!(c.cite.ends_with("Tabla 5A"), "{}", c.cite);
        assert!(
            c.caption()
                .starts_with("Gravedad API: 32,0 °API @ 60 °F · D1298-24")
        );
        let en = api_card(
            Lang::En,
            &r,
            &observed_inputs(Lang::En, &d.form),
            "D1298",
            "5A",
        );
        assert_eq!(en.main_value, "32.0");
        assert_eq!(en.lang, "en");
        fixture("api", &c);
    }

    /// «Compartir» de VCF con §11.1.7.1 ej. 1 (densidad a 15 °C, −32,8 °C, 24,6 bar y volumen).
    #[test]
    fn share_card_of_vcf() {
        let d = form::vcf_from_query(
            "?d15=772.3&t=-32.8&ut=C&p=24.6&up=bar&grupo=crudo&base=15C&v=9885",
        );
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        let f = d.form;
        let v = f.compute(None).unwrap();
        let vb = f.volume(&v.vcf).and_then(|x| x.ok());
        let c = vcf_card(
            Lang::Es,
            &v,
            VcfShare {
                density: "772,3 kg/m³ a 15 °C".into(),
                t: "-32,8 °C".into(),
                p: "24,6 bar".into(),
                base: Base::C15,
                vol: Some("9885".into()),
                vol_base: vb,
                cite: "API MPMS 11.1-2004 §11.1.7.1 (Tipo 1M)".into(),
            },
        );
        assert_eq!(
            c.main_value,
            n(Lang::Es, form::fmt_factor(v.vcf.ctpl_rounded))
        );
        assert_eq!(c.main_unit, "CTPL (VCF)");
        assert!(c.rows.iter().any(|(k, _)| k == "CTL"));
        assert!(vb.is_some() && c.rows.len() == 4, "{:?}", c.rows);
        assert!(c.inputs.iter().any(|(_, v)| v == "24,6 bar"));
        // Los volúmenes dicen su unidad: la del volumen medido.
        assert!(
            c.rows
                .iter()
                .any(|(k, _)| k.ends_with("misma unidad que el volumen medido"))
        );
        assert!(
            c.inputs
                .iter()
                .any(|(k, v)| v == "9885" && k.ends_with("en la unidad en que se midió"))
        );
        fixture("vcf", &c);
    }

    /// El botón «Compartir» sale solo en la app de Android.
    #[test]
    fn share_button_only_on_android() {
        #[component]
        fn R(lang: Lang) -> Element {
            let d = form::from_query("?tipo=api&valor=33.2&t=77&ut=F").unwrap();
            let r = d.form.compute().unwrap();
            let inputs = observed_inputs(lang, &d.form);
            rsx! { BaseResults { r, lang, inputs, table: "5A".to_string() } }
        }
        for android_app in [false, true] {
            ANDROID_TEST.with(|c| c.set(android_app));
            let mut dom = VirtualDom::new_with_props(R, RProps { lang: Lang::Es });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            assert_eq!(html.contains("share-btn"), android_app);
        }
        ANDROID_TEST.with(|c| c.set(false));
    }

    /// Con `COMPARTIR_FIXTURES`, deja el código que dibuja cada imagen para que CI la genere en
    /// Chrome (tools/imagen_compartir.mjs) y quede con las capturas.
    fn fixture(name: &str, c: &share::Card) {
        if let Ok(dir) = std::env::var("COMPARTIR_FIXTURES") {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(format!("{dir}/{name}.js"), share::js(c)).unwrap();
            std::fs::write(format!("{dir}/{name}.txt"), c.caption()).unwrap();
        }
    }
}
