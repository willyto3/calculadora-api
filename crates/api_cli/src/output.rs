//! Resultado de un comando: texto, JSON de una línea o tarjeta PNG ([`crate::card`]).

pub enum Value {
    /// Valor de reporte, ya redondeado: número y decimales.
    Rounded(f64, usize),
    /// Valor sin redondear (doble precisión).
    Raw(f64),
    Text(String),
}

pub struct Row {
    /// Clave estable para JSON (ASCII, con la unidad).
    pub key: &'static str,
    /// Etiqueta en español para el texto.
    pub label: String,
    pub value: Value,
    pub unit: &'static str,
}

impl Row {
    /// Valor con sus decimales, sin unidad. Punto decimal.
    pub fn shown(&self) -> String {
        match &self.value {
            Value::Rounded(x, d) => format!("{x:.d$}"),
            Value::Raw(x) => format!("{x:.12}"),
            Value::Text(s) => s.clone(),
        }
    }

    pub fn is_raw(&self) -> bool {
        matches!(self.value, Value::Raw(_))
    }
}

#[derive(Default)]
pub struct Output {
    /// Datos dados por el usuario: etiqueta y valor con unidad.
    pub inputs: Vec<(String, String)>,
    /// Clave de la fila que responde la pregunta; va primero y en grande en la tarjeta.
    pub main: &'static str,
    pub rows: Vec<Row>,
    pub standard: String,
    /// Normas del encabezado de la tarjeta: la primera en negrita. Vacío = API MPMS 11.1.
    pub norms: (&'static str, &'static str),
    /// Lo que el usuario no dio y se tomó por defecto.
    pub assumptions: Vec<String>,
    pub warnings: Vec<String>,
    /// Calculadora web con los mismos datos.
    pub link: Option<String>,
    /// Ruta de la tarjeta PNG ya guardada.
    pub image: Option<String>,
}

pub fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn json_list(items: &[String]) -> String {
    let v: Vec<String> = items.iter().map(|s| json_str(s)).collect();
    format!("[{}]", v.join(","))
}

impl Output {
    pub fn rounded(
        &mut self,
        key: &'static str,
        label: &str,
        x: f64,
        dec: usize,
        unit: &'static str,
    ) {
        self.rows.push(Row {
            key,
            label: label.into(),
            value: Value::Rounded(x, dec),
            unit,
        });
    }

    pub fn raw(&mut self, key: &'static str, label: &str, x: f64, unit: &'static str) {
        self.rows.push(Row {
            key,
            label: label.into(),
            value: Value::Raw(x),
            unit,
        });
    }

    pub fn text(&mut self, key: &'static str, label: &str, s: &str) {
        self.rows.push(Row {
            key,
            label: label.into(),
            value: Value::Text(s.into()),
            unit: "",
        });
    }

    pub fn input(&mut self, label: &str, value: String) {
        self.inputs.push((label.into(), value));
    }

    pub fn main_row(&self) -> &Row {
        self.rows
            .iter()
            .find(|r| r.key == self.main)
            .unwrap_or(&self.rows[0])
    }

    /// Los supuestos en una frase, o `None` si el usuario dio todo.
    pub fn assumptions_line(&self) -> Option<String> {
        (!self.assumptions.is_empty()).then(|| self.assumptions.join("; "))
    }

    pub fn render(&self, json: bool) -> String {
        if json { self.to_json() } else { self.to_text() }
    }

    fn to_text(&self) -> String {
        let m = self.main_row();
        let mut o = format!(
            "RESULTADO: {}\n",
            format!("{} = {} {}", m.label, m.shown(), m.unit).trim_end()
        );
        if let Some(s) = self.assumptions_line() {
            o.push_str(&format!("Supuestos: {s}\n"));
        }
        o.push_str(&format!("Norma: {}\n", self.standard));
        for w in &self.warnings {
            o.push_str(&format!("AVISO: {w}\n"));
        }
        if let Some(l) = &self.link {
            o.push_str(&format!("Enlace: {l}\n"));
        }
        if let Some(i) = &self.image {
            o.push_str(&format!("Imagen: {i}\n"));
        }
        for (title, raw) in [("Reporte (redondeado)", false), ("Sin redondear", true)] {
            if !self.rows.iter().any(|r| r.is_raw() == raw) {
                continue;
            }
            o.push_str(&format!("{title}\n"));
            for r in self.rows.iter().filter(|r| r.is_raw() == raw) {
                o.push_str(format!("  {}: {} {}", r.label, r.shown(), r.unit).trim_end());
                o.push('\n');
            }
        }
        o.push_str(&format!("Calculado con: {}\n", crate::version()));
        o
    }

    fn to_json(&self) -> String {
        let m = self.main_row();
        let mut parts = vec![format!(
            "\"resultado\":{}",
            json_str(format!("{} = {} {}", m.label, m.shown(), m.unit).trim_end())
        )];
        parts.extend(self.rows.iter().map(|r| {
            let v = match &r.value {
                Value::Rounded(x, d) => format!("{x:.d$}"),
                Value::Raw(x) => format!("{x:?}"),
                Value::Text(s) => json_str(s),
            };
            format!("{}:{v}", json_str(r.key))
        }));
        parts.push(format!("\"supuestos\":{}", json_list(&self.assumptions)));
        parts.push(format!("\"norma\":{}", json_str(&self.standard)));
        parts.push(format!("\"avisos\":{}", json_list(&self.warnings)));
        for (k, v) in [("enlace", &self.link), ("imagen", &self.image)] {
            if let Some(v) = v {
                parts.push(format!("\"{k}\":{}", json_str(v)));
            }
        }
        parts.push(format!("\"version\":{}", json_str(&crate::version())));
        format!("{{{}}}\n", parts.join(","))
    }
}
