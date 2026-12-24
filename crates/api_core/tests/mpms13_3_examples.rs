//! Ejemplos de API MPMS 13.3 (2017): §5.5.5.4 (ejemplos 1 a 3) y Anexo B.1.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms13_3::*;

#[test]
fn examples_5_5_5_4() {
    // Ejemplo 1: cinco factores de prueba.
    let a = type_a(&[0.9745, 0.9741, 0.9746, 0.9744, 0.9746]).unwrap();
    assert_eq!(r(a.mean, 1e-5), 0.97444);
    assert_eq!(r(a.s, 1e-6), 0.000207);
    assert_eq!(r(a.u, 1e-7), 0.0000927);
    // La norma divide la u ya redondeada.
    assert_eq!(r(r(a.u, 1e-7) * 100.0 / 0.97444, 1e-5), 0.00951);
    // Ejemplo 2: cinco corridas dentro de 0,05 %.
    let (s, u) = from_range(0.0005, 5).unwrap();
    assert_eq!((r(s, 1e-6), r(u, 1e-7)), (0.000215, 0.0000961));
    // Ejemplo 3: ±0,15 % al 95 %.
    assert_eq!(r(u_normal(0.15, 1.96), 1e-4), 0.0765);
}

#[test]
fn annex_b1_meter_factor() {
    // MF de un probador bidireccional, todas las u relativas en %.
    let p = 1e-2;
    let pulses = r(u_rectangular(100.0 / 13818.4), 1e-4);
    assert_eq!((r(100.0 / 13818.4, 1e-4), pulses), (0.0072, 0.0042));
    let unc = [
        (1.0, 0.0128),
        (1.0, 0.0014),
        (1.0, 0.0077),
        (-1.0, pulses),
        (1.0, 0.0092),
        (1.0, 0.0287),
    ]
    .map(|(c, u)| Component { c, u: u * p });
    let pair = |u: f64| {
        vec![
            Correlated {
                r: 1.0,
                c: 1.0,
                u: u * p,
            },
            Correlated {
                r: 1.0,
                c: -1.0,
                u: u * p,
            },
        ]
    };
    let uy = combine(&unc, &[pair(0.0638), pair(0.0111)]);
    assert!((uy * uy - 1.15106e-7).abs() < 5e-12, "{}", uy * uy);
    assert_eq!(r(uy * 100.0, 1e-4), 0.0339);
    assert_eq!(r(expanded(uy, 2.0) * 100.0, 0.01), 0.07);
}
