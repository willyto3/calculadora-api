//! «Compartir» en Android: arma una imagen con el cálculo (la gota, los datos, el resultado con
//! sus unidades, la norma y la fecha) y abre el menú de compartir del teléfono, con una línea de
//! texto con el mismo resultado. Sirve para WhatsApp y cualquier otra app que reciba imágenes.
//!
//! La imagen se dibuja en un `<canvas>` dentro de la WebView (mismas letras que la app) y llega
//! a Rust como PNG en base64; en Android se guarda en la caché de la app y se comparte por un
//! FileProvider propio (`<paquete>.compartir`), sin permisos nuevos. Siempre es clara, para
//! leerse igual en un chat claro u oscuro. Los pasos del cálculo no van: siguen en «Copiar pasos».

use crate::i18n::Lang;
use dioxus::prelude::*;
use serde::Serialize;

/// Lo que lleva la imagen, ya escrito en el idioma de la app.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Card {
    /// Lengua para la fecha («es», «en» o «pt»).
    pub lang: String,
    /// Nombre de la calculadora (p. ej. «Gravedad API»).
    pub title: String,
    /// Qué es la cifra principal (p. ej. «Resultado a condiciones base»).
    pub main_label: String,
    pub main_value: String,
    pub main_unit: String,
    /// Otros resultados, con su unidad en el valor.
    pub rows: Vec<(String, String)>,
    /// Título de la sección de datos y los datos de entrada, con sus unidades.
    pub data_title: String,
    pub inputs: Vec<(String, String)>,
    /// Norma, sección y tabla del cálculo.
    pub cite: String,
    /// «Calculadora API · Black Dog Solutions · v…».
    pub footer: String,
}

impl Card {
    /// Línea de texto que acompaña a la imagen (en WhatsApp sale como pie de la foto).
    pub fn caption(&self) -> String {
        format!(
            "{}: {} {} · {} · Calculadora API",
            self.title, self.main_value, self.main_unit, self.cite
        )
    }
}

/// La gota del logo como PNG en data URL (dentro de `assets/logo.svg`).
fn logo_data_url() -> &'static str {
    const SVG: &str = include_str!("../assets/logo.svg");
    let start = SVG.find("data:image/png;base64,").unwrap_or(0);
    let rest = &SVG[start..];
    &rest[..rest.find('"').unwrap_or(rest.len())]
}

/// Código para `document::eval`: dibuja la tarjeta y devuelve el PNG en base64.
pub fn js(card: &Card) -> String {
    let data = serde_json::to_string(card).unwrap_or_else(|_| "{}".into());
    format!(
        "const c = {data}; const logo = {logo};\n{DRAW}",
        logo = crate::steps::js_string(logo_data_url())
    )
}

/// Dibujo de la tarjeta: 1080 px de ancho y el alto que pida el contenido.
const DRAW: &str = r#"
const W = 1080, P = 64, ACC = '#b5581b', INK = '#1f2328', MUTED = '#59636e', LINE = '#d8dee4';
const F = (w, s) => `${w} ${s}px Roboto, "Segoe UI", system-ui, sans-serif`;
const cv = document.createElement('canvas'); cv.width = W; cv.height = 4000;
const x = cv.getContext('2d'); x.textBaseline = 'alphabetic';
x.fillStyle = '#ffffff'; x.fillRect(0, 0, W, 4000);
function wrap(t, font, max) {
  x.font = font; const out = []; let line = '';
  for (const w of String(t).split(' ')) {
    const tr = line ? line + ' ' + w : w;
    if (x.measureText(tr).width > max && line) { out.push(line); line = w; } else line = tr;
  }
  if (line) out.push(line); return out;
}
let y = P;
const img = new Image();
await new Promise((ok) => { img.onload = ok; img.onerror = ok; img.src = logo; });
if (img.naturalWidth) x.drawImage(img, P, y, 104, 104);
x.fillStyle = INK; x.font = F(700, 46); x.fillText('Calculadora API', P + 128, y + 50);
x.fillStyle = MUTED; x.font = F(400, 34); x.fillText(c.title, P + 128, y + 96);
y += 140;
x.fillStyle = ACC; x.fillRect(P, y, W - 2 * P, 6); y += 62;
x.fillStyle = MUTED; x.font = F(400, 32); x.fillText(c.main_label, P, y); y += 120;
x.fillStyle = ACC; x.font = F(700, 124); x.fillText(c.main_value, P, y);
const vw = x.measureText(c.main_value).width;
x.fillStyle = INK; x.font = F(400, 46); x.fillText(c.main_unit, P + vw + 20, y);
y += 40;
function rows(list) {
  for (const [k, v] of list) {
    y += 20;
    const lab = wrap(k, F(400, 32), (W - 2 * P) * 0.55);
    const val = wrap(v, F(500, 34), (W - 2 * P) * 0.43);
    const n = Math.max(lab.length, val.length);
    for (let i = 0; i < n; i++) {
      y += 44;
      if (lab[i]) { x.fillStyle = MUTED; x.font = F(400, 32); x.fillText(lab[i], P, y); }
      if (val[i]) { x.fillStyle = INK; x.font = F(500, 34); x.textAlign = 'right'; x.fillText(val[i], W - P, y); x.textAlign = 'left'; }
    }
    y += 18; x.fillStyle = LINE; x.fillRect(P, y, W - 2 * P, 2);
  }
}
rows(c.rows);
y += 72; x.fillStyle = INK; x.font = F(700, 36); x.fillText(c.data_title, P, y); y += 4;
rows(c.inputs);
y += 40;
for (const l of wrap(c.cite, F(400, 30), W - 2 * P)) { y += 42; x.fillStyle = MUTED; x.font = F(400, 30); x.fillText(l, P, y); }
y += 56;
let fecha = '';
try { fecha = new Date().toLocaleDateString(c.lang, { year: 'numeric', month: 'long', day: 'numeric' }); } catch (e) {}
x.fillStyle = MUTED; x.font = F(400, 28);
for (const l of wrap([fecha, c.footer].filter(Boolean).join(' · '), F(400, 28), W - 2 * P)) { x.fillText(l, P, y); y += 40; }
const H = Math.ceil(y + P - 40);
const out = document.createElement('canvas'); out.width = W; out.height = H;
const o = out.getContext('2d'); o.fillStyle = '#ffffff'; o.fillRect(0, 0, W, H);
o.drawImage(cv, 0, 0);
o.strokeStyle = LINE; o.lineWidth = 4; o.strokeRect(2, 2, W - 4, H - 4);
return out.toDataURL('image/png').split(',')[1];
"#;

/// Botón «Compartir» (solo en la app de Android).
#[component]
pub fn ShareButton(lang: Lang, card: Card) -> Element {
    let t = lang.tr();
    let mut failed = use_signal(|| false);
    rsx! {
        button {
            r#type: "button",
            class: "link-btn share-btn",
            onclick: move |_| {
                let code = js(&card);
                let caption = card.caption();
                let title = lang.tr().share_title;
                spawn(async move {
                    let png = document::eval(&code).join::<String>().await.unwrap_or_default();
                    failed.set(send(&png, &caption, title).is_err());
                });
            },
            span { aria_hidden: "true", dangerous_inner_html: SHARE_ICON }
            "{t.share}"
        }
        if failed() {
            p { class: "error", role: "status", "{t.share_failed}" }
        }
    }
}

const SHARE_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="5" r="3"/><circle cx="6" cy="12" r="3"/><circle cx="18" cy="19" r="3"/><path d="M8.6 13.5l6.8 4M15.4 6.5l-6.8 4"/></svg>"#;

/// Abre el menú de compartir de Android con la imagen (PNG en base64) y el texto.
#[cfg(target_os = "android")]
fn send(png_b64: &str, caption: &str, title: &str) -> Result<(), String> {
    use base64::Engine;
    let png = base64::engine::general_purpose::STANDARD
        .decode(png_b64.trim())
        .map_err(|e| e.to_string())?;
    if png.is_empty() {
        return Err("imagen vacía".into());
    }
    android::share_png(&png, caption, title)
}

#[cfg(not(target_os = "android"))]
fn send(_png_b64: &str, _caption: &str, _title: &str) -> Result<(), String> {
    Err("compartir solo existe en Android".into())
}

#[cfg(target_os = "android")]
mod android {
    use jni::JNIEnv;
    use jni::objects::{JClass, JObject, JValue};

    pub fn share_png(png: &[u8], caption: &str, title: &str) -> Result<(), String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
        let r = run(&mut env, &activity, png, caption, title);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        r.map_err(|e| e.to_string())
    }

    fn run(
        env: &mut JNIEnv,
        activity: &JObject,
        png: &[u8],
        caption: &str,
        title: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Archivo en la caché de la app: cacheDir/compartir/calculadora-api.png.
        let cache = env
            .call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?
            .l()?;
        let dir = env
            .call_method(&cache, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let dir: String = env.get_string(&dir.into())?.into();
        let folder = format!("{dir}/compartir");
        std::fs::create_dir_all(&folder)?;
        let path = format!("{folder}/calculadora-api.png");
        std::fs::write(&path, png)?;
        let jpath = env.new_string(&path)?;
        let file = env.new_object(
            "java/io/File",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&jpath)],
        )?;
        // content:// del FileProvider de la app (la clase se carga con el cargador de la app).
        let pkg = env
            .call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])?
            .l()?;
        let pkg: String = env.get_string(&pkg.into())?.into();
        let authority = env.new_string(format!("{pkg}.compartir"))?;
        let loader = env
            .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
            .l()?;
        let name = env.new_string("androidx.core.content.FileProvider")?;
        let class = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&name)],
            )?
            .l()?;
        let provider = JClass::from(class);
        let uri = env
            .call_static_method(
                &provider,
                "getUriForFile",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
                &[
                    JValue::Object(activity),
                    JValue::Object(&authority),
                    JValue::Object(&file),
                ],
            )?
            .l()?;
        // Intent ACTION_SEND con la imagen y el texto, permiso de lectura y vista previa.
        let action = env.new_string("android.intent.action.SEND")?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action)],
        )?;
        let mime = env.new_string("image/png")?;
        env.call_method(
            &intent,
            "setType",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&mime)],
        )?;
        let k_stream = env.new_string("android.intent.extra.STREAM")?;
        env.call_method(
            &intent,
            "putExtra",
            "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
            &[JValue::Object(&k_stream), JValue::Object(&uri)],
        )?;
        let k_text = env.new_string("android.intent.extra.TEXT")?;
        let text = env.new_string(caption)?;
        env.call_method(
            &intent,
            "putExtra",
            "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&k_text), JValue::Object(&text)],
        )?;
        let empty = env.new_string("")?;
        let clip = env
            .call_static_method(
                "android/content/ClipData",
                "newRawUri",
                "(Ljava/lang/CharSequence;Landroid/net/Uri;)Landroid/content/ClipData;",
                &[JValue::Object(&empty), JValue::Object(&uri)],
            )?
            .l()?;
        env.call_method(
            &intent,
            "setClipData",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&clip)],
        )?;
        // FLAG_GRANT_READ_URI_PERMISSION
        env.call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(1)],
        )?;
        let jtitle = env.new_string(title)?;
        let chooser = env
            .call_static_method(
                "android/content/Intent",
                "createChooser",
                "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                &[JValue::Object(&intent), JValue::Object(&jtitle)],
            )?
            .l()?;
        env.call_method(
            activity,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&chooser)],
        )?;
        Ok(())
    }
}
