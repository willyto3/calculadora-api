//! Lectura de argumentos: `--clave valor`, sin dependencias externas.

use api_core::OutOfRange;
use std::cell::RefCell;
use std::fmt;

#[derive(Debug)]
pub enum CliError {
    /// Argumentos no válidos.
    Usage(String),
    /// La norma no define el cálculo con esos datos.
    Range(String),
}

impl CliError {
    pub fn exit_code(&self) -> u8 {
        match self {
            CliError::Usage(_) => 64,
            CliError::Range(_) => 2,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(m) => write!(f, "Argumentos no válidos: {m}. Usa --help."),
            CliError::Range(m) => write!(f, "{m}"),
        }
    }
}

impl From<OutOfRange> for CliError {
    fn from(e: OutOfRange) -> Self {
        CliError::Range(e.to_string())
    }
}

pub struct Args {
    pairs: Vec<(String, String)>,
    flags: Vec<String>,
    used: RefCell<Vec<String>>,
}

impl Args {
    /// `flag_names`: opciones sin valor. Rechaza opciones repetidas.
    pub fn parse(argv: &[String], flag_names: &[&str]) -> Result<Self, CliError> {
        let (mut pairs, mut flags) = (Vec::<(String, String)>::new(), Vec::new());
        let mut it = argv.iter();
        while let Some(a) = it.next() {
            let Some(key) = a.strip_prefix("--") else {
                return Err(CliError::Usage(format!("no se esperaba «{a}»")));
            };
            if flag_names.contains(&key) {
                flags.push(key.to_string());
                continue;
            }
            let (key, value) = match key.split_once('=') {
                Some((k, v)) => (k, v.to_string()),
                None => match it.next() {
                    Some(v) => (key, v.clone()),
                    None => return Err(CliError::Usage(format!("falta el valor de --{key}"))),
                },
            };
            if pairs.iter().any(|(k, _)| k == key) {
                return Err(CliError::Usage(format!("--{key} está repetido")));
            }
            pairs.push((key.to_string(), value));
        }
        Ok(Self {
            pairs,
            flags,
            used: RefCell::default(),
        })
    }

    pub fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.used.borrow_mut().push(name.to_string());
        self.pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn number(&self, name: &str) -> Result<Option<f64>, CliError> {
        self.text(name)
            .map(|s| {
                s.replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| CliError::Usage(format!("--{name} no es un número: «{s}»")))
            })
            .transpose()
    }

    pub fn required(&self, name: &str) -> Result<f64, CliError> {
        self.number(name)?
            .ok_or_else(|| CliError::Usage(format!("falta --{name}")))
    }

    /// Busca el texto de la opción en una lista cerrada de valores.
    pub fn choice<T: Copy>(&self, name: &str, all: &[(&str, T)]) -> Result<Option<T>, CliError> {
        let Some(s) = self.text(name) else {
            return Ok(None);
        };
        all.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(s))
            .map(|(_, v)| Some(*v))
            .ok_or_else(|| {
                let keys: Vec<&str> = all.iter().map(|(k, _)| *k).collect();
                CliError::Usage(format!("--{name} debe ser {}", keys.join(", ")))
            })
    }

    pub fn required_choice<T: Copy>(&self, name: &str, all: &[(&str, T)]) -> Result<T, CliError> {
        self.choice(name, all)?
            .ok_or_else(|| CliError::Usage(format!("falta --{name}")))
    }

    /// Rechaza opciones que ningún comando leyó: un nombre mal escrito no se ignora.
    pub fn finish(&self) -> Result<(), CliError> {
        let used = self.used.borrow();
        match self.pairs.iter().find(|(k, _)| !used.contains(k)) {
            Some((k, _)) => Err(CliError::Usage(format!("--{k} no aplica aquí"))),
            None => Ok(()),
        }
    }
}
