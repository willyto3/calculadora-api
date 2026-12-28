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

#[test]
fn guide_try() {
    for q in [
        "tipo=api&valor=26.8&t=91.4&t2=91.4&ut=F&grupo=producto&menisco=-0.1&cert-termometro=0.2",
        "pantalla=vcf&api=24.7&t=60&ut=F&p=0&up=psig&grupo=crudo&base=60F&v=8250",
        "pantalla=conversiones&md=24.7&umd=api&grupo=crudo&q=5000&uq=bbl&masa=vacio",
        "pantalla=probador&modo=pasada&llenados=11551.20%2012.5%2081.4%0A11550.60%20-6%2081.6&gcm=26.5&tp=81.2&pp=0&gc=18.6&pared=simple&id=12&wt=0.375&e=30000000",
        "pantalla=estadistica&modo=xmr&mf=1.0007%0A1.0008%0A1.0008%0A1.0009%0A1.0009%0A1.0010%0A1.0010%0A1.0011",
        "pantalla=marina&modo=primario&viajes=512340%20511420%0A498760%20497710%0A505215%20504480%0A520330%20519290%0A488945%20488160%0A518000%20514720",
        "pantalla=aforo&modo=circunferencia&c=377.42&t=0.5&cinta=0.0154&salto=no",
        "pantalla=masa-presion&modo=masa&up=kpa&p1=92.4&dens=p2&p2=71.35&h=2.5&techo=fijo&p3=0.6&ht=14.6",
        "pantalla=camion&modo=estatico&lo=17.5&lc=9.25&dl=0.005&lt=20&dlt=0.01&api=33.4&dapi=0.1&t=86&dt=0.5&p=0&dp=0&sw=0.25&dsw=0.05",
        "pantalla=camion&modo=estatico&lo=17.5&lc=9.25&dl=0.01&lt=20&dlt=0.01&api=33.4&dapi=0.1&t=86&dt=0.25&p=0&dp=0&sw=0.25&dsw=0.05",
        "pantalla=evaporacion&modo=vertical&dv=60&hs=40&hlx=37&hln=4&techo=cono&aislado=no&tmax=88&tmin=72&sol=1600&abs=0.25&prod=crudo&mv=50&pv=valor&pva=2.80&pvx=3.05&pvn=2.56&mov=q&q=600000&junta=sold",
        "pantalla=tanque&base=60F&tov=84310.55&fw=126.40&d=24.7&ud=api&grupo=crudo&tl=98.6&sw=0.35&ctsh=no&masa=aire&ton=mt",
        "pantalla=marina&modo=primario&viajes=512340%20511420%0A498760%20497710%0A505215%20504480%0A520330%20519290%0A488945%20488160%0A515600%20514720",
        "pantalla=orificio&modo=caudal&u=usc&fluido=gr&d=3&dt=6.065&mp=304&mt=carbono&dp=160&p=450&toma=arriba&t=85&gr=0.62&zs=0.9977&zf=0.9420&pasos=1",
        "pantalla=probador&modo=gravimetrico&sis=usc&sent=uni&pg=interno&elev=8600&dpes=7.84&gcg=18.6&idg=12&wtg=0.375&eg=30000000&gin=377125%2082%2081.2%2042%200%20240%0A377140%2082%2081.3%2042%200%20330%0A377135%2082%2081.3%2042%200%20240&pasos=1",
        "pantalla=gas-natural&modo=gas&u=usc&comp=Metano%2094%201010%200.5539%200.0116%0AEtano%206%201769.7%201.0382%200.0238&pb=14.73&agua=saturado&pasos=1",
        "pantalla=gas-natural&modo=gas&u=usc&comp=Metano%2094%201010%200.5539%200.0116%0AEtano%206%201769.7%201.0382%200.0238&pb=14.73&agua=base&pasos=1",
    ] {
        println!("PANTALLA ?{q}\n{}\n{:?}\n", screen_text(q), problems(q));
    }
}
