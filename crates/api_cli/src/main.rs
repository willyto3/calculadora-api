//! Calculadora API de Black Dog Solutions en línea de comandos.
//!
//! Usa el mismo núcleo (`api_core`) que la app web y Android; aquí no hay ninguna fórmula,
//! solo lectura de argumentos, avisos y formato. Códigos de salida: 0 bien, 1 falló
//! `--test`, 2 fuera de rango de la norma, 64 argumentos no válidos.

mod args;
mod card;
mod commands;
mod convert;
mod core_calls;
mod link;
mod output;
mod selftest;

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

const HELP: &str = "\
Calculadora API (Black Dog Solutions): ASTM D1298-24 §10, API MPMS 11.1-2004 y 11.5.

  calculadora-api lectura --tipo api|dr|d15|d20 --valor N --t N [--t2 N] --ut F|C
        [--grupo crudo|producto|lubricante] [--menisco N] [--cert-hidrometro N]
        [--cert-termometro N] [--sin-vidrio]
      Lectura de hidrómetro -> °API, DR 60/60 °F, densidad a 15, 20 °C y 60 °F.
      d15 y d20: kg/m³ con escala a 15 o 20 °C. --t2 es la temperatura final (se promedia).
      Menisco y certificados van con su signo, en la unidad de lo que corrigen.
      --sin-vidrio omite la corrección del vidrio; para un densímetro es mejor `linea`.

  calculadora-api vcf --api N|--dr N|--d60 N|--d15 N|--d20 N --t N --ut F|C
        [--p N --up psig|kpa|bar] [--base 60F|15C|20C] [--grupo ...] [--alfa60 N] [--v N [--uv U]]
      Densidad base -> CTL, CPL, CTPL (VCF) de t y P a la base. Sin --base usa la de la
      densidad: 60 °F para api, dr y d60; 15 °C para d15; 20 °C para d20.
      Con --v, el volumen medido a t y P llevado a la base. --uv (bbl, gal, m3, l) es la
      unidad en que se dio y en la que sale; sin ella el resultado va sin unidad.

  calculadora-api linea --valor N --tipo api|dr|kgm3 --t N --ut F|C --base 60F|15C|20C
        [--p N --up psig|kpa|bar] [--grupo ...] [--alfa60 N]
        [--tm N [--pm N]] [--v N [--uv U] --ven densidad|medidor]
      Densidad de densímetro en línea o digital, a t y P (sin corrección de vidrio) ->
      densidad base. Con --tm y --pm (condición del medidor), densidad y CTPL del medidor
      (Tipo 3). Con --v, volumen a la base; --ven dice dónde se midió.

  calculadora-api convertir --t N --ut F|C | --p N --up psig|kpa|bar
                          | --d N --ud api|dr|kgm3 | --a N --ua F|C
      Cambia la unidad de un valor (temperatura con su IPTS-68, presión, densidad a 60 °F o
      α60 en 10⁻⁶). No lleva una densidad de una temperatura a otra.

  calculadora-api masa --api N|--dr N|--d15 N [--grupo ...] [--q N --uq U [--a U]]
        [--masa vacio|aire]
      MPMS 11.5: pasa una cantidad entre volumen y masa. U: bbl, gal (a 60 °F), m3, l (a
      15 °C), mt, lt, st, kg, lb. Sin --q, los factores por unidad de volumen.

  calculadora-api calibracion --densidad N --t-cal N --ref N
      kg/m³ de un hidrómetro calibrado a --t-cal °C, llevada a la referencia --ref °C (Ec. 10).

  calculadora-api nucleo FUNCIÓN ...   funciones de MPMS 11.1 para otros scripts (JSON)
  calculadora-api lote [--json]     un caso por línea en la entrada estándar
  calculadora-api --test            ejemplos de las normas
  calculadora-api --version

Opciones comunes: --grupo (por defecto crudo), --json, --imagen RUTA.png (tarjeta con los datos,
el resultado y la norma). --alfa60 en 1/°F (tablas C).
Las unidades de temperatura y presión son obligatorias; la presión es manométrica. Acepta coma o punto decimal.";

/// Versión del paquete y huella del código del núcleo con que se compiló.
fn version() -> String {
    format!(
        "calculadora-api {} (núcleo {})",
        env!("CARGO_PKG_VERSION"),
        option_env!("API_CORE_HASH").unwrap_or("sin huella")
    )
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "--help") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match argv.first().map(String::as_str) {
        None | Some("-h" | "ayuda") => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("{}", version());
            ExitCode::SUCCESS
        }
        Some("--test") => selftest::run(),
        Some("nucleo") => match core_calls::run(&argv[1..]) {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(e.exit_code())
            }
        },
        Some("lote") => batch(argv.iter().any(|a| a == "--json")),
        Some(_) => {
            let json = argv.iter().any(|a| a == "--json");
            match commands::run(&argv) {
                Ok(o) => {
                    print!("{}", o.render(json));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code())
                }
            }
        }
    }
}

/// Una línea de argumentos por caso; los errores salen en su lugar y no detienen el lote.
fn batch(json: bool) -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut worst = 0;
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else {
            eprintln!("no se pudo leer la entrada (¿texto UTF-8?)");
            return ExitCode::from(64);
        };
        let argv: Vec<String> = line.split_whitespace().map(String::from).collect();
        if argv.is_empty() {
            continue;
        }
        let text = match commands::run(&argv) {
            Ok(o) => o.render(json),
            Err(e) => {
                worst = worst.max(e.exit_code());
                if json {
                    format!("{{\"error\":{}}}\n", output::json_str(&e.to_string()))
                } else {
                    format!("{e}\n")
                }
            }
        };
        let head = if json {
            String::new()
        } else {
            format!("== {}\n", line.trim())
        };
        if write!(out, "{head}{text}").is_err() {
            return ExitCode::SUCCESS; // la salida se cerró (por ejemplo, `head`)
        }
    }
    ExitCode::from(worst)
}
