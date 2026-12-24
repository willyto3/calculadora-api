//! Lo escrito en las siete calculadoras se guarda en `sessionStorage` del navegador, para que
//! sobreviva a una recarga de la página. Dura lo que dure la pestaña (o la app abierta en
//! Android): al cerrarla, se borra. No sale del equipo.
//!
//! Se guarda un solo objeto JSON con un formulario por calculadora. Cada uno se lee por
//! separado: si uno está dañado o es de otra versión con campos de otro tipo, ese vuelve a sus
//! valores iniciales y los demás se conservan. Los campos que falten toman su valor inicial
//! (`#[serde(default)]`) y los que sobren se ignoran.

use crate::conv::ConvForm;
use crate::fluids::FluidsForm;
use crate::form::{LineForm, ObservedForm, VcfForm};
use crate::meter::MeterForm;
use crate::modules::ModForm;
use crate::tank::TankForm;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Clave en `sessionStorage`. Si un día cambia el formato sin poder leer el anterior, se cambia
/// el número y lo viejo se ignora.
pub const KEY: &str = "calculadora-api.datos.v1";

/// Formularios leídos de lo guardado; `None` = no había o no se pudo leer.
#[derive(Debug, Default, PartialEq)]
pub struct Saved {
    pub api: Option<ObservedForm>,
    pub vcf: Option<VcfForm>,
    pub line: Option<LineForm>,
    pub conv: Option<ConvForm>,
    pub tank: Option<TankForm>,
    pub fluids: Option<FluidsForm>,
    pub meter: Option<MeterForm>,
    /// Pantallas descritas por datos (`modules`), por la clave de cada pantalla.
    pub modules: Option<BTreeMap<String, ModForm>>,
}

/// Vista de los siete formularios para guardarlos.
pub struct Forms<'a> {
    pub api: &'a ObservedForm,
    pub vcf: &'a VcfForm,
    pub line: &'a LineForm,
    pub conv: &'a ConvForm,
    pub tank: &'a TankForm,
    pub fluids: &'a FluidsForm,
    pub meter: &'a MeterForm,
    pub modules: &'a BTreeMap<String, ModForm>,
}

fn field<T: DeserializeOwned>(m: &Map<String, Value>, k: &str) -> Option<T> {
    serde_json::from_value(m.get(k)?.clone()).ok()
}

/// Lee lo guardado. Nunca falla: lo que no se entiende se descarta.
pub fn load(json: &str) -> Saved {
    let Ok(Value::Object(m)) = serde_json::from_str::<Value>(json) else {
        return Saved::default();
    };
    Saved {
        api: field(&m, "api"),
        vcf: field(&m, "vcf"),
        line: field(&m, "linea"),
        conv: field(&m, "conversiones"),
        tank: field(&m, "tanque"),
        fluids: field(&m, "agua-etanol"),
        meter: field(&m, "medidor"),
        modules: field(&m, "modulos"),
    }
}

/// Texto JSON con los siete formularios.
pub fn dump(f: &Forms) -> String {
    let mut m = Map::new();
    let mut put = |k: &str, v: serde_json::Result<Value>| {
        if let Ok(v) = v {
            m.insert(k.to_string(), v);
        }
    };
    put("api", serde_json::to_value(f.api));
    put("vcf", serde_json::to_value(f.vcf));
    put("linea", serde_json::to_value(f.line));
    put("conversiones", serde_json::to_value(f.conv));
    put("tanque", serde_json::to_value(f.tank));
    put("agua-etanol", serde_json::to_value(f.fluids));
    put("medidor", serde_json::to_value(f.meter));
    put("modulos", serde_json::to_value(f.modules));
    Value::Object(m).to_string()
}

/// JavaScript que lee lo guardado (texto vacío si no hay o no se puede).
pub fn js_read() -> String {
    format!(
        "let s = null; try {{ s = sessionStorage.getItem('{KEY}'); }} catch (e) {{}} return s || '';"
    )
}

/// JavaScript que guarda el JSON dado.
pub fn js_write(json: &str) -> String {
    // Un texto JSON es también un literal de cadena válido en JavaScript.
    let lit = serde_json::to_string(json).unwrap_or_else(|_| "\"\"".into());
    format!("try {{ sessionStorage.setItem('{KEY}', {lit}); }} catch (e) {{}}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (
        ObservedForm,
        VcfForm,
        LineForm,
        ConvForm,
        TankForm,
        FluidsForm,
    ) {
        let api = ObservedForm {
            value: "28,5".into(),
            t: "31".into(),
            ..Default::default()
        };
        let tank = TankForm {
            tov: "1234".into(),
            ..Default::default()
        };
        let fluids = FluidsForm {
            mode: "mezcla".into(),
            pct: "10".into(),
            ..Default::default()
        };
        (
            api,
            VcfForm::default(),
            LineForm::default(),
            ConvForm::default(),
            tank,
            fluids,
        )
    }

    #[test]
    fn round_trip_keeps_every_form() {
        let (api, vcf, line, conv, tank, fluids) = sample();
        let meter = crate::meter::meter_from_query("?iv=100&d=30&t=70&mf=1.0012").0;
        let json = dump(&Forms {
            api: &api,
            vcf: &vcf,
            line: &line,
            conv: &conv,
            tank: &tank,
            fluids: &fluids,
            meter: &meter,
            modules: &Default::default(),
        });
        let s = load(&json);
        assert_eq!(s.api.as_ref(), Some(&api));
        assert_eq!(s.vcf.as_ref(), Some(&vcf));
        assert_eq!(s.line.as_ref(), Some(&line));
        assert_eq!(s.conv.as_ref(), Some(&conv));
        assert_eq!(s.tank.as_ref(), Some(&tank));
        assert_eq!(s.fluids.as_ref(), Some(&fluids));
        assert_eq!(s.meter.as_ref(), Some(&meter));
    }

    #[test]
    fn nothing_or_garbage_gives_nothing() {
        assert_eq!(load(""), Saved::default());
        assert_eq!(load("no es json"), Saved::default());
        assert_eq!(load("[1, 2]"), Saved::default());
        assert_eq!(load("{\"api\": "), Saved::default());
    }

    #[test]
    fn one_bad_form_does_not_lose_the_others() {
        // `api` con un campo de otro tipo; `tanque` bien.
        let s = load(r#"{"api": {"value": 5}, "tanque": {"tov": "99"}}"#);
        assert_eq!(s.api, None);
        let tank = s.tank.unwrap();
        assert_eq!(tank.tov, "99");
        // Lo que falta toma el valor inicial.
        let d = TankForm::default();
        assert_eq!(tank.d_unit, d.d_unit);
    }

    #[test]
    fn older_or_newer_versions_still_load() {
        // Campos que ya no existen se ignoran; los nuevos toman su valor inicial.
        let s = load(r#"{"agua-etanol": {"modo_viejo": "x", "pct": "15"}, "otra": 1}"#);
        let f = s.fluids.unwrap();
        assert_eq!(f.pct, "15");
        assert_eq!(f.mode, FluidsForm::default().mode);
    }

    #[test]
    fn write_script_quotes_the_json() {
        let js = js_write(r#"{"a":"it's \"x\""}"#);
        assert!(js.contains(r#""{\"a\":\"it's \\\"x\\\"\"}""#), "{js}");
    }
}
