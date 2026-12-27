//! Compara el programa con los resultados congelados de las calculadoras de Python, que
//! hacen de referencia independiente después de retirarlas.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn matches_frozen_python_results() {
    let cases: Vec<Vec<&str>> = include_str!("python_reference.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('|').collect())
        .collect();
    let mut child = Command::new(env!("CARGO_BIN_EXE_calculadora-api"))
        .args(["lote", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input: String = cases.iter().map(|c| format!("{}\n", c[0])).collect();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    writer.join().unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), cases.len());
    for (c, got) in cases.iter().zip(lines) {
        let field = format!("\"{}\":", c[1]);
        let value = got.split_once(&field).map(|(_, rest)| {
            let end = rest.find([',', '}']).unwrap();
            rest[..end].parse::<f64>().unwrap()
        });
        match (c[2], value) {
            ("ERR", None) => assert!(got.starts_with("{\"error\":"), "{}: {got}", c[0]),
            (want, Some(x)) if want != "ERR" => {
                let want: f64 = want.parse().unwrap();
                // 1e-10: deja pasar la diferencia de `exp` entre sistemas, no la de fórmula.
                assert!(
                    (x - want).abs() <= 1e-10 * want.abs(),
                    "{}: {x} != {want}",
                    c[0]
                );
            }
            _ => panic!("{}: se esperaba {} y salió {got}", c[0], c[2]),
        }
    }
}
