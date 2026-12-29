//! Ejemplos de API MPMS 17.4 (2016): A.3.1 y C.3.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms17_4::*;
use api_core::norm::Reason;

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

const A31: WedgeInput = WedgeInput {
    u: 4.90,
    d: 20.18,
    trim: 5.30,
    lbp: 220.0,
    s: 0.19,
    l: 35.35,
    table_volume: Some(100.0),
    by_head: false,
};

/// Donde no hay cuña no sale un volumen: punto de sondeo fuera del tanque o nada contra el
/// mamparo, por la popa y por la proa.
#[test]
fn no_wedge_is_an_error() {
    for by_head in [false, true] {
        let i = WedgeInput {
            u: 50.0,
            by_head,
            ..A31
        };
        assert_eq!(wedge(&i).unwrap_err().reason, Reason::GaugePoint);
    }
    // A = −0,008 por la popa: daba −0,83 bbl.
    let i = WedgeInput {
        u: 0.5,
        d: 25.0,
        trim: 6.0,
        lbp: 200.0,
        s: 0.0,
        l: 30.0,
        ..A31
    };
    assert_eq!(wedge(&i).unwrap_err().reason, Reason::NoLiquid);
    // Lo mismo por la proa, con el punto a 0,5 del mamparo de proa.
    let i = WedgeInput {
        u: 29.5,
        by_head: true,
        ..i
    };
    assert_eq!(wedge(&i).unwrap_err().reason, Reason::NoLiquid);
    assert_eq!(
        wedge(&WedgeInput { trim: 0.0, ..A31 }).unwrap_err().reason,
        Reason::Invalid
    );
}

/// C.1 c): con el sondeo en cero el punto está seco; se calcula, pero marcado.
#[test]
fn dry_gauge_point_is_flagged() {
    assert!(!wedge(&A31).unwrap().dry);
    let w = wedge(&WedgeInput { s: 0.0, ..A31 }).unwrap();
    assert!(w.dry && w.volume.is_some());
}

/// Por la proa (C.2.2, nota) el punto a 4,90 del mamparo de proa da la misma cuña.
#[test]
fn reverse_wedge_mirrors() {
    let head = wedge(&WedgeInput {
        u: 35.35 - 4.90,
        by_head: true,
        ..A31
    })
    .unwrap();
    assert_eq!(r(head.a, 1e-9), r(wedge(&A31).unwrap().a, 1e-9));
}
