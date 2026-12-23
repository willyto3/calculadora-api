//! API MPMS 11.3.4 (2019): escenario 4 (§6.5, Tabla 9) y algunos casos de la Tabla C.6.
//!
//! Los casos de la Tabla C.6 se reproducen a 10⁻⁶ m³ con el Fs del etanol de 11.3.3
//! (ver `fs_ethanol`).

use api_core::mpms11_3_4::{ctpl_to_base, scenario4};

#[test]
fn section_6_5_example() {
    // 10 % nominal, etanol 788,0 kg/m³, mezcla 753,0 kg/m³, 53,0 °F, 75,0 psig, 99,613 m³.
    let s = scenario4(10.0, 788.0, 753.0, 53.0, 75.0).unwrap();
    let first = &s.steps[0];
    assert!((first.excess_volume - 0.001453).abs() < 5e-7);
    assert!((first.rho_bge_adjusted - 754.094).abs() < 5e-4);
    assert!((first.rho_bob - 750.327).abs() < 5e-4);
    assert!((s.steps[1].rho_bob - 750.360).abs() < 5e-4);
    assert!((s.rho60_bob - 750.360).abs() < 5e-4);
    assert!(
        (s.factors.ctpl - 1.005517).abs() < 5e-7,
        "CTPL {}",
        s.factors.ctpl
    );
    assert!((99.613 * s.factors.ctpl - 100.163).abs() < 5e-4);
}

#[test]
fn table_c6_sample_cases() {
    // (caso, % nominal, ρ etanol, ρ mezcla, °F, psig, volumen a 60 °F de 1000 m³ observados).
    let cases = [
        (1, 10.0, 796.0, 744.0, 45.0, 12.0, 1010.960869),
        (2, 20.0, 794.0, 778.0, -12.0, 2.0, 1047.587172),
        (6, 10.0, 792.0, 765.0, 84.0, 0.0, 983.139568),
        (7, 85.0, 792.0, 778.0, 108.0, 25.0, 969.282734),
        (23, 15.0, 793.0, 796.0, 64.0, 5.0, 997.652356),
        (24, 10.0, 795.0, 736.0, 105.0, 12.0, 966.565357),
        (34, 10.0, 789.0, 756.0, 0.0, 22.0, 1042.153371),
        (36, 85.0, 788.0, 770.0, -18.0, 19.0, 1049.681130),
    ];
    for (n, pct, re, rb, t, p, v60) in cases {
        let s = scenario4(pct, re, rb, t, p).unwrap();
        let got = 1000.0 * s.factors.ctpl;
        assert!((got - v60).abs() < 5e-6, "caso {n}: {got} vs {v60}");
    }
}

#[test]
fn section_5_3_other_bases() {
    // 99,926 m³ a 57 °F y 30 psig, BOB de 781 kg/m³, φ = 0,492, ρ60 de la mezcla 783,368.
    let (obs, b15) = ctpl_to_base(0.492, 781.0, 57.0, 30.0, 59.0).unwrap();
    assert!((obs.ctpl - 1.0021125).abs() < 5e-8, "{}", obs.ctpl);
    assert!((b15 - 1.0006388).abs() < 5e-8, "{b15}");
    assert!((99.926 * obs.ctpl / b15 - 100.073).abs() < 5e-4);
    // La norma imprime ρ15 = 779,358, el mismo valor que a 20 °C: errata; Ec. 10 da 783,868.
    assert!((783.368 * b15 - 783.868).abs() < 5e-4);
    let (_, b20) = ctpl_to_base(0.492, 781.0, 57.0, 30.0, 68.0).unwrap();
    assert!((b20 - 0.994881).abs() < 5e-7, "{b20}");
    assert!((99.926 * obs.ctpl / b20 - 100.652).abs() < 5e-4);
    assert!((783.368 * b20 - 779.358).abs() < 5e-4);
}
