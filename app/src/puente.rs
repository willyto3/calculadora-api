//! Puente con la página: historial, almacenamiento, foco, portapapeles, tema y título. Todo
//! vive en `puente.js`.
//!
//! - En la web (wasm32), wasm-bindgen importa `puente.js` como módulo y la app llama sus
//!   funciones directamente: no se arma código con el constructor `Function`, así la política
//!   de contenido (CSP) no necesita `'unsafe-eval'` (Dioxus lo usa en `document::eval` y en
//!   `document::Title`).
//! - En Android y en las pruebas, el mismo archivo se corre con `document::eval` (allí no hay
//!   CSP), sin los `export`. En las pruebas sin navegador las llamadas no hacen nada.

#[cfg(all(feature = "web", target_arch = "wasm32"))]
mod imp {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/src/puente.js")]
    extern "C" {
        #[wasm_bindgen(js_name = historyState)]
        fn history_state_js() -> String;
        #[wasm_bindgen(js_name = listenBack)]
        fn listen_back_js(cb: &Closure<dyn FnMut(String)>);
        #[wasm_bindgen(js_name = screenTop)]
        pub fn screen_top();
        #[wasm_bindgen(js_name = narrow)]
        fn narrow_js() -> bool;
        #[wasm_bindgen(js_name = closeHelp)]
        pub fn close_help();
        #[wasm_bindgen(js_name = openHelp)]
        pub fn open_help(key: &str);
        #[wasm_bindgen(js_name = goTo)]
        pub fn go_to(key: &str);
        #[wasm_bindgen(js_name = openLinked)]
        pub fn open_linked(key: &str, narrow: bool);
        #[wasm_bindgen(js_name = replaceHome)]
        pub fn replace_home();
        #[wasm_bindgen(js_name = watchResult)]
        fn watch_result_js(cb: &Closure<dyn FnMut(bool)>);
        #[wasm_bindgen(js_name = liveSummary)]
        pub fn live_summary();
        #[wasm_bindgen(js_name = goResult)]
        pub fn go_result();
        #[wasm_bindgen(js_name = focusId)]
        pub fn focus_id(id: &str, later: bool);
        #[wasm_bindgen(js_name = focusHelpBtn)]
        pub fn focus_help_btn();
        #[wasm_bindgen(js_name = getTheme)]
        fn get_theme_js() -> String;
        #[wasm_bindgen(js_name = applyTheme)]
        pub fn apply_theme(theme: &str, save: bool);
        #[wasm_bindgen(js_name = getLang)]
        fn get_lang_js() -> String;
        #[wasm_bindgen(js_name = saveLang)]
        pub fn save_lang(key: &str);
        #[wasm_bindgen(js_name = setDocLang)]
        pub fn set_doc_lang(key: &str);
        #[wasm_bindgen(js_name = setTitle)]
        pub fn set_title(title: &str);
        #[wasm_bindgen(js_name = search)]
        fn search_js() -> String;
        #[wasm_bindgen(js_name = storeRead)]
        fn store_read_js(key: &str) -> String;
        #[wasm_bindgen(js_name = storeWrite)]
        pub fn store_write(key: &str, value: &str);
        #[wasm_bindgen(js_name = sleep)]
        async fn sleep_js(ms: u32);
        #[wasm_bindgen(js_name = copyText)]
        async fn copy_text_js(t: &str) -> JsValue;
        #[wasm_bindgen(js_name = pageAddress)]
        fn page_address_js() -> String;
    }

    pub async fn history_state() -> String {
        history_state_js()
    }
    pub async fn narrow() -> bool {
        narrow_js()
    }
    pub async fn get_theme() -> String {
        get_theme_js()
    }
    pub async fn get_lang() -> String {
        get_lang_js()
    }
    pub async fn search() -> String {
        search_js()
    }
    pub async fn store_read(key: &str) -> String {
        store_read_js(key)
    }
    pub async fn sleep(ms: u32) {
        sleep_js(ms).await
    }
    pub async fn copy_text(t: &str) -> bool {
        copy_text_js(t).await.as_bool().unwrap_or(false)
    }
    pub async fn page_address() -> String {
        page_address_js()
    }

    /// Cada cambio del historial llega por un canal y se atiende dentro de la app (la
    /// función de JavaScript corre fuera del ciclo de Dioxus).
    pub async fn listen_back(mut on: impl FnMut(String)) {
        use futures_util::StreamExt;
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<String>();
        let cb = Closure::<dyn FnMut(String)>::new(move |s: String| {
            let _ = tx.unbounded_send(s);
        });
        listen_back_js(&cb);
        cb.forget();
        while let Some(s) = rx.next().await {
            on(s);
        }
    }

    pub async fn watch_result(mut on: impl FnMut(bool)) {
        use futures_util::StreamExt;
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<bool>();
        let cb = Closure::<dyn FnMut(bool)>::new(move |b: bool| {
            let _ = tx.unbounded_send(b);
        });
        watch_result_js(&cb);
        cb.forget();
        while let Some(b) = rx.next().await {
            on(b);
        }
    }
}

#[cfg(not(all(feature = "web", target_arch = "wasm32")))]
mod imp {
    use dioxus::prelude::*;
    use std::sync::LazyLock;

    /// `puente.js` sin los `export`, para correrlo con `document::eval`.
    static PRELUDE: LazyLock<String> = LazyLock::new(|| {
        include_str!("puente.js")
            .replace("export async function", "async function")
            .replace("export function", "function")
    });

    /// Texto de JavaScript entre comillas (JSON es un literal válido).
    fn lit(s: &str) -> String {
        serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
    }

    fn run(call: &str) -> document::Eval {
        document::eval(&format!("{}\nreturn await {call};", *PRELUDE))
    }

    async fn get<T: serde::de::DeserializeOwned + Default>(call: &str) -> T {
        run(call).join::<T>().await.unwrap_or_default()
    }

    pub fn screen_top() {
        run("screenTop()");
    }
    pub fn close_help() {
        run("closeHelp()");
    }
    pub fn open_help(key: &str) {
        run(&format!("openHelp({})", lit(key)));
    }
    pub fn go_to(key: &str) {
        run(&format!("goTo({})", lit(key)));
    }
    pub fn open_linked(key: &str, narrow: bool) {
        run(&format!("openLinked({}, {narrow})", lit(key)));
    }
    pub fn replace_home() {
        run("replaceHome()");
    }
    pub fn live_summary() {
        run("liveSummary()");
    }
    pub fn go_result() {
        run("goResult()");
    }
    pub fn focus_id(id: &str, later: bool) {
        run(&format!("focusId({}, {later})", lit(id)));
    }
    pub fn focus_help_btn() {
        run("focusHelpBtn()");
    }
    pub fn apply_theme(theme: &str, save: bool) {
        run(&format!("applyTheme({}, {save})", lit(theme)));
    }
    pub fn save_lang(key: &str) {
        run(&format!("saveLang({})", lit(key)));
    }
    pub fn set_doc_lang(key: &str) {
        run(&format!("setDocLang({})", lit(key)));
    }
    pub fn set_title(title: &str) {
        run(&format!("setTitle({})", lit(title)));
    }
    pub fn store_write(key: &str, value: &str) {
        run(&format!("storeWrite({}, {})", lit(key), lit(value)));
    }

    pub async fn history_state() -> String {
        get("historyState()").await
    }
    pub async fn narrow() -> bool {
        get("narrow()").await
    }
    pub async fn get_theme() -> String {
        get("getTheme()").await
    }
    pub async fn get_lang() -> String {
        get("getLang()").await
    }
    pub async fn search() -> String {
        get("search()").await
    }
    pub async fn store_read(key: &str) -> String {
        get(&format!("storeRead({})", lit(key))).await
    }
    pub async fn sleep(ms: u32) {
        let _: i32 = get(&format!("sleep({ms}).then(() => 0)")).await;
    }
    pub async fn copy_text(t: &str) -> bool {
        get(&format!("copyText({})", lit(t))).await
    }
    pub async fn page_address() -> String {
        get("pageAddress()").await
    }

    #[cfg(test)]
    #[test]
    fn values_are_quoted_for_javascript() {
        // Comillas, barras y saltos de línea quedan dentro del literal.
        assert_eq!(
            lit(r#"{"a":"it's \"x\""}"#),
            r#""{\"a\":\"it's \\\"x\\\"\"}""#
        );
        assert_eq!(lit("a\nb"), r#""a\nb""#);
    }

    pub async fn listen_back(mut on: impl FnMut(String)) {
        let mut ev = document::eval(&format!(
            "{}\nlistenBack((m) => dioxus.send(m)); await new Promise(() => {{}});",
            *PRELUDE
        ));
        while let Ok(s) = ev.recv::<String>().await {
            on(s);
        }
    }

    pub async fn watch_result(mut on: impl FnMut(bool)) {
        let mut ev = document::eval(&format!(
            "{}\nwatchResult((m) => dioxus.send(m)); await new Promise(() => {{}});",
            *PRELUDE
        ));
        while let Ok(b) = ev.recv::<bool>().await {
            on(b);
        }
    }
}

pub use imp::*;

#[cfg(test)]
mod tests {
    /// Cada función que usa Rust existe en `puente.js` (exportada) y el texto sin `export`
    /// queda como JavaScript de funciones sueltas para Android.
    #[test]
    fn every_bridge_function_is_exported() {
        let js = include_str!("puente.js");
        for f in [
            "historyState",
            "listenBack",
            "tabIntoView",
            "screenTop",
            "narrow",
            "closeHelp",
            "openHelp",
            "goTo",
            "openLinked",
            "replaceHome",
            "watchResult",
            "liveSummary",
            "goResult",
            "focusId",
            "focusHelpBtn",
            "getTheme",
            "applyTheme",
            "getLang",
            "saveLang",
            "setDocLang",
            "setTitle",
            "search",
            "storeRead",
            "storeWrite",
            "sleep",
            "copyText",
            "pageAddress",
        ] {
            assert!(
                js.contains(&format!("export function {f}("))
                    || js.contains(&format!("export async function {f}(")),
                "falta {f}"
            );
        }
        let plain = super::imp_prelude_for_tests();
        assert!(!plain.contains("export "));
    }
}

/// En la web nada fuera del puente usa `document::eval` ni `document::Title` (los dos arman
/// código con `Function`, que la CSP no deja). Solo `share.rs`, que corre en Android.
#[cfg(test)]
#[test]
fn no_eval_outside_the_bridge() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name == "puente.rs" || name == "share.rs" {
            continue;
        }
        let src = std::fs::read_to_string(&p).unwrap();
        for bad in ["document::eval", "document::Title", "use_eval"] {
            assert!(!src.contains(bad), "{name} usa {bad}");
        }
    }
}

#[cfg(all(test, not(all(feature = "web", target_arch = "wasm32"))))]
fn imp_prelude_for_tests() -> String {
    include_str!("puente.js")
        .replace("export async function", "async function")
        .replace("export function", "function")
}
