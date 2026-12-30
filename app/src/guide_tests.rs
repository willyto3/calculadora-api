//! Prueba de la guía de estudio (`docs/guia-de-estudio/`): abre el enlace de cada ejemplo, dibuja su
//! pantalla y revisa que cada dato y cada número de las tablas de la guía estén ahí. Si un cambio de
//! la calculadora mueve un resultado, dice cuál.
//!
//! En las tablas la primera columna repite el nombre que sale en la pantalla. La columna «Escribe»
//! son los datos, que también tienen que ir en el enlace, y «Valor», los resultados.

use crate::*;
use std::path::{Path, PathBuf};

const WEB: &str = "https://willyto3.github.io/calculadora-api/";

fn guide_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/guia-de-estudio")
}

/// Los archivos de los ejemplos de una carpeta (empiezan por su número), en orden.
fn examples(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let n = file_name(p);
            n.ends_with(".md") && n.starts_with(|c: char| c.is_ascii_digit())
        })
        .collect();
    v.sort();
    v
}

fn file_name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

/// La pantalla que abre el enlace, con sus datos, como la arma `App`.
#[component]
fn Linked(query: String) -> Element {
    let q = query.as_str();
    let lang = Lang::Es;
    let obs = use_signal(|| form::from_query(q).map(|d| d.form).unwrap_or_default());
    let vcf = use_signal(|| form::vcf_from_query(q).form);
    let line = use_signal(|| form::line_from_query(q).form);
    let conv = use_signal(|| conv::conv_from_query(q).0);
    let tank = use_signal(|| tank::tank_from_query(q).0);
    let fluids = use_signal(|| fluids::fluids_from_query(q).0);
    let meter = use_signal(|| meter::meter_from_query(q).0);
    let mods = use_signal(|| {
        let mut m = std::collections::BTreeMap::new();
        if let Ok(Some(s)) = form::screen_from_query(q)
            && let Some(spec) = modules::spec(s)
        {
            m.insert(s.key().to_string(), spec.parse_query(q).0);
        }
        m
    });
    match form::screen_from_query(q).ok().flatten() {
        None => {
            let r = obs.read().compute();
            rsx! {
                ObservedSection { obs, lang }
                if let Ok(r) = &r {
                    BaseResults { r: r.clone(), lang }
                }
            }
        }
        Some(Screen::Vcf) => rsx! { VcfScreen { vcf, from_result: None, lang } },
        Some(Screen::Line) => rsx! { LineScreen { line, lang } },
        Some(Screen::Conv) => rsx! { ConvScreen { conv, lang } },
        Some(Screen::Tank) => rsx! { TankScreen { tank, lang } },
        Some(Screen::Fluids) => rsx! { FluidsScreen { fluids, lang } },
        Some(Screen::Meter) => rsx! { MeterScreen { meter, lang } },
        Some(screen) => rsx! { ModuleScreen { mods, screen, lang } },
    }
}

/// Parámetros del enlace que la pantalla no pudo usar. `Err` si la pantalla no existe.
fn problems(q: &str) -> Result<Vec<&'static str>, ()> {
    Ok(match form::screen_from_query(q)? {
        None => form::from_query(q).ok_or(())?.problems,
        Some(Screen::Vcf) => form::vcf_from_query(q).problems,
        Some(Screen::Line) => form::line_from_query(q).problems,
        Some(Screen::Conv) => conv::conv_from_query(q).1,
        Some(Screen::Tank) => tank::tank_from_query(q).1,
        Some(Screen::Fluids) => fluids::fluids_from_query(q).1,
        Some(Screen::Meter) => meter::meter_from_query(q).1,
        Some(s) => modules::spec(s).ok_or(())?.parse_query(q).1,
    })
}

/// Texto de la pantalla, sin etiquetas y con los espacios seguidos en uno.
fn screen_text(q: &str) -> String {
    let mut dom = VirtualDom::new_with_props(
        Linked,
        LinkedProps {
            query: q.to_string(),
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => {
                inside = true;
                out.push(' ');
            }
            '>' if inside => inside = false,
            _ if inside => {}
            c => out.push(c),
        }
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#38;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&");
    squeeze(&out)
}

fn squeeze(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Números de un texto (coma decimal, o punto en el enlace) con sus decimales.
fn numbers_in(s: &str, sep: char) -> Vec<(f64, usize)> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        // Un dígito pegado a una letra es parte de un nombre (P1, H₂O, x1), no un valor.
        let named = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        if !c[i].is_ascii_digit() || named {
            i += 1;
            continue;
        }
        let negative =
            i > 0 && (c[i - 1] == '-' || c[i - 1] == '−') && (i < 2 || !c[i - 2].is_alphanumeric());
        let mut text = String::new();
        let mut decimals = 0;
        let mut seen = false;
        while i < c.len() {
            if c[i].is_ascii_digit() {
                text.push(c[i]);
                decimals += usize::from(seen);
            } else if c[i] == sep && !seen && c.get(i + 1).is_some_and(char::is_ascii_digit) {
                text.push('.');
                seen = true;
            } else {
                break;
            }
            i += 1;
        }
        let x: f64 = text.parse().unwrap();
        out.push((if negative { -x } else { x }, decimals));
    }
    out
}

/// ¿Está `x`, dado con `decimals` decimales, entre los números de la pantalla?
fn has(found: &[(f64, usize)], x: f64, decimals: usize) -> bool {
    let half = 0.5 * 10f64.powi(-(decimals as i32));
    found
        .iter()
        .any(|(y, d)| *d >= decimals && (x - y).abs() <= half * (1.0 + 1e-6))
}

/// ¿Sale el nombre y, enseguida, todos los números de la celda?
fn shown(text: &str, label: &str, cell: &str) -> bool {
    let wanted = numbers_in(cell, ',');
    !wanted.is_empty()
        && text.match_indices(label).any(|(i, _)| {
            let after: String = text[i + label.len()..].chars().take(320).collect();
            let found = numbers_in(&after, ',');
            wanted.iter().all(|(x, d)| has(&found, *x, *d))
        })
}

/// Lo que no cuadra entre un ejemplo de la guía y su pantalla.
fn check(md: &str, q: &str) -> Vec<String> {
    let text = screen_text(q);
    if std::env::var("DUMP_GUIA").is_ok() {
        println!("PANTALLA ?{q}\n{text}\n");
    }
    let link = numbers_in(&form::url_decode(q).unwrap(), '.');
    let mut bad = Vec::new();
    let (mut rows, mut kind) = (0, "");
    for l in md.lines() {
        if !l.starts_with('|') {
            kind = "";
            continue;
        }
        let cells: Vec<String> = l
            .trim_matches('|')
            .split('|')
            .map(|c| squeeze(&c.replace("**", "")))
            .collect();
        if kind.is_empty() {
            kind = if cells.last().is_some_and(|c| c == "Valor") {
                "valor"
            } else if cells.get(1).is_some_and(|c| c == "Escribe") {
                "dato"
            } else {
                "otra"
            };
            continue;
        }
        if cells[0].starts_with("---") {
            continue;
        }
        let label = &cells[0];
        let ok = match kind {
            "valor" => shown(&text, label, cells.last().unwrap()),
            "dato" => {
                let v = &cells[1];
                let numeric = v.chars().all(|c| c.is_ascii_digit() || " ,-".contains(c));
                text.contains(label.as_str())
                    && if numeric {
                        let n = numbers_in(v, ',');
                        !n.is_empty() && n.iter().all(|(x, _)| link.iter().any(|(y, _)| x == y))
                    } else {
                        text.contains(v.as_str())
                    }
            }
            _ => continue,
        };
        rows += 1;
        if !ok {
            bad.push(format!("{label}: {}", cells[1..].join(" | ")));
        }
    }
    if rows < 8 {
        bad.push(format!("solo {rows} renglones comprobados"));
    }
    bad
}

/// El enlace del ejemplo, desde el `?`.
fn link_of(md: &str) -> Option<&str> {
    let i = md.find(&format!("]({WEB}?"))?;
    let q = &md[i + WEB.len() + 3..];
    Some(&q[..q.find(')')?])
}

#[test]
fn study_guide_matches_the_screens() {
    let dir = guide_dir();
    let index = std::fs::read_to_string(dir.join("README.md")).unwrap();
    let mut bad = Vec::new();
    let published = examples(&dir);
    assert!(published.len() >= 15, "faltan ejemplos en {dir:?}");
    for (p, soon) in published
        .iter()
        .map(|p| (p, false))
        .chain(examples(&dir.join("proximas")).iter().map(|p| (p, true)))
    {
        let name = file_name(p);
        let md = std::fs::read_to_string(p).unwrap();
        let Some(q) = link_of(&md) else {
            bad.push(format!("{name}: sin enlace a la calculadora"));
            continue;
        };
        if !soon && !index.contains(&format!("]({name})")) {
            bad.push(format!("{name}: no está en la tabla del README"));
        }
        match problems(q) {
            Ok(p) if p.is_empty() => {
                bad.extend(check(&md, q).into_iter().map(|b| format!("{name}: {b}")));
            }
            // La calculadora de este ejemplo aún no está en esta versión.
            _ if soon => {}
            other => bad.push(format!("{name}: el enlace no sirve ({other:?})")),
        }
    }
    assert!(
        bad.is_empty(),
        "la guía de estudio y la pantalla no coinciden:\n{}",
        bad.join("\n")
    );
}

#[test]
fn guide_check_notices_a_wrong_number() {
    let q = "pantalla=vcf&api=24.7&t=98.6&ut=F&p=45&up=psig&grupo=crudo&base=60F&v=8250";
    let text = screen_text(q);
    assert!(shown(&text, "CTPL (VCF)", "0,98406"));
    assert!(!shown(&text, "CTPL (VCF)", "0,98407"));
    assert!(!shown(&text, "CTPL (VCF)", "sin número"));
    assert_eq!(
        numbers_in("P1 = -0,30 % a 60 °F", ','),
        [(-0.30, 2), (60.0, 0)]
    );
}
