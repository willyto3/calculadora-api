//! Ejemplos de API MPMS 17.4 (2016): A.3.1 y C.3.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms17_4::*;

#[test]
fn example_a3_1() {
    // U 4,90 m, D 20,18 m, asiento 5,30 m, LBP 220 m, S 0,19 m, L 35,35 m; Tv a 0,148 m = 379,68 bbl.
    let w = wedge(&WedgeInput {
        u: 4.90,
        d: 20.18,
        trim: 5.30,
        lbp: 220.0,
        s: 0.19,
        l: 35.35,
        table_volume: Some(379.68),
        by_head: false,
    })
    .unwrap();
    assert_eq!(r(w.f, 1e-5), 0.02409);
    assert_eq!(r(w.a, 0.001), 0.296);
    assert!(w.is_wedge);
    // En cadena (§7) da 132,12 bbl; la norma imprime 131,98 con redondeos intermedios.
    assert_eq!(r(w.volume.unwrap(), 0.01), 132.12);
    let printed = r(379.68 * 0.296, 0.01) / r(35.35 * 0.02409, 1e-5);
    assert_eq!(r(printed, 0.01), 131.98);
    assert_eq!(r(r(w.a, 0.001) / 0.02409, 0.001), 12.287);
}

#[test]
fn example_c3_simplified() {
    // Asiento 4,00 m y LBP 230 m: F 0,01739; A 0,05 m y W 8,00 m.
    let v = wedge_simplified(0.05, 8.00, 0.01739);
    assert_eq!(r(v, 0.001), 0.575);
    assert_eq!(r(v * 6.289812, 0.01), 3.62);
}

#[test]
fn no_wedge_when_past_the_tank() {
    // A / F = U − D · F + S / F = 21,995 m, más que los 10 m del tanque.
    let w = wedge(&WedgeInput {
        u: 2.0,
        d: 1.0,
        trim: 1.0,
        lbp: 200.0,
        s: 0.1,
        l: 10.0,
        table_volume: Some(100.0),
        by_head: false,
    })
    .unwrap();
    assert!(!w.is_wedge && w.volume.is_none());
}
