//! API MPMS 11.3.4 (2019): escenarios 1 a 3 (§6.2 a §6.4, Tablas 3 a 7, y algunos casos del
//! Anexo C, Tablas C.1 a C.5), escenario 4 (§6.5, Tabla 9) y algunos casos de la Tabla C.6.
//!
//! Los casos de la Tabla C.6 se reproducen a 10⁻⁶ m³ con el Fs del etanol de 11.3.3
//! (ver `fs_ethanol`).

use api_core::mpms11_3_4::{
    Blending, BlendingError, BlendingSteps, EthanolStream, FlowCondition, ctpl_to_base, scenario1,
    scenario2, scenario3, scenario4,
};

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

fn at(t_f: f64, p_psig: f64) -> FlowCondition {
    FlowCondition { t_f, p_psig }
}

#[track_caller]
fn near(what: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{what}: {got}, norma {want}");
}

/// Datos del ejemplo de §6.2 a §6.4 (Tabla 2): m³, °F, psig y kg/m³.
const ETHANOL: EthanolStream = EthanolStream {
    volume: 49.644,
    at: FlowCondition {
        t_f: 76.0,
        p_psig: 54.0,
    },
    rho60: 788.0,
};

/// Salidas comunes de las Tablas 3, 4 y 6, con las cifras impresas.
#[track_caller]
fn common_outputs(r: &Blending) {
    near("CTPL etanol", r.ctpl_ethanol, 0.990713, 5e-7);
    near("V60 etanol", r.v60_ethanol, 49.183, 5e-4);
    near("V60 BOB", r.v60_bob, 50.817, 5e-4);
    near("V60 BGE", r.v60_bge, 100.137, 5e-4);
    near("% etanol", r.volume_percent, 49.116, 5e-4);
    near("ρ60 BGE", r.rho60_bge, 783.368, 5e-4);
    near("ρ BGE", r.rho_bge, 785.023, 5e-4);
    near("φ", r.phi, 0.492, 5e-4);
    near("Vε", r.excess_volume, 0.001372, 5e-7);
    near("CTPL BGE", r.factors.ctpl, 1.002112, 1e-6);
    near("V BOB", r.v_bob.unwrap(), 50.603, 5e-4);
}

#[test]
fn section_6_2_scenario_1() {
    let bob = at(53.0, 36.0);
    let bge = at(57.0, 30.0);
    let r = scenario1(ETHANOL, 50.603, bob, 781.0, bge, Some(99.926)).unwrap();
    common_outputs(&r);
    near("CTPL BOB", r.ctpl_bob.unwrap(), 1.004229, 5e-7);
    assert_eq!(r.steps, BlendingSteps::Direct);
    // Sin el volumen medido de la mezcla sale lo mismo, y el volumen que debe leerse.
    let r = scenario1(ETHANOL, 50.603, bob, 781.0, bge, None).unwrap();
    common_outputs(&r);
    near("V BGE", r.v_bge, 99.926, 5e-4);
}

#[test]
fn section_6_3_scenario_2() {
    let r = scenario2(ETHANOL, 781.0, Some(at(53.0, 36.0)), 99.926, at(57.0, 30.0)).unwrap();
    common_outputs(&r);
    let BlendingSteps::Two(s) = &r.steps else {
        panic!("sin vueltas")
    };
    // Tabla 5: tres vueltas.
    assert_eq!(s.len(), 3);
    // La Tabla 5 imprime 50,933 y el paso 11, 50,934: sin redondear es 50,9335.
    near("paso 3", s[0].v60_bob_start, 50.9335, 5e-5);
    near("paso 5", s[0].excess_volume, 0.001373, 5e-7);
    near("paso 6", s[0].volume_percent, 49.059, 1e-3);
    near("paso 7", s[0].rho60_bge, 783.363, 5e-4);
    near("paso 8", s[0].ctpl_bge, 1.002113, 5e-7);
    near("paso 9", s[0].v60_bge, 100.137, 5e-4);
    near("paso 10", s[0].v60_bob, 50.816, 5e-4);
    near("paso 11", s[0].convergence, 2.3e-3, 5e-5);
    near("paso 11, vuelta 2", s[1].convergence, 1.3e-5, 5e-7);
    near("paso 11, vuelta 3", s[2].convergence, 7.9e-8, 1e-9);
}

#[test]
fn section_6_4_scenario_3() {
    // ρ de la mezcla con las cifras del paso 3 (la Tabla 2 la imprime 785,023).
    let r = scenario3(
        ETHANOL,
        Some(at(53.0, 36.0)),
        99.926,
        785.023289,
        at(57.0, 30.0),
    )
    .unwrap();
    common_outputs(&r);
    near("ρ60 BOB", r.rho60_bob, 781.0, 5e-4);
    let BlendingSteps::Three(s) = &r.steps else {
        panic!("sin vueltas")
    };
    // Tabla 7: tres vueltas.
    assert_eq!(s.len(), 3);
    near("paso 3", s[0].rho60_bge_start, 783.569, 5e-4);
    near("paso 4", s[0].v60_bge_mass, 100.112, 5e-4);
    near("paso 6", s[0].volume_percent, 49.129, 1e-3);
    near("paso 8", s[0].excess_volume, 0.001412, 5e-6);
    near("paso 9", s[0].v60_bob, 50.787, 1e-3);
    near("paso 10", s[0].rho60_bob_mass, 781.5, 0.05);
    near("paso 13", s[0].rho60_bge, 783.372, 1e-2);
    near("paso 14", s[0].v60_bge, 100.137, 1e-3);
    near("paso 15", s[0].convergence, 2.51e-4, 2e-5);
}

/// Un caso del Anexo C con sus tres escenarios (Tablas C.1 a C.5): entradas de C.1 y C.2 y
/// resultados de C.3, C.4 y C.5. Imprime la mayor diferencia relativa.
fn annex_c_case(c: &[f64]) -> [f64; 3] {
    let (n, c1, c2, c3, c4, c5) = (
        c[0],
        &c[1..11],
        &c[11..18],
        &c[18..24],
        &c[24..30],
        &c[30..],
    );
    let bob = at(c1[1], c1[2]);
    let bge = at(c1[8], c1[9]);
    let e = EthanolStream {
        volume: c2[2],
        at: at(c1[5], c1[6]),
        rho60: c1[7],
    };
    let max = |pairs: &[(f64, f64)]| {
        pairs
            .iter()
            .map(|(a, b)| ((a - b) / b).abs())
            .fold(0.0, f64::max)
    };
    let get = |r: Result<Blending, BlendingError>, k: u8| {
        r.unwrap_or_else(|e| panic!("caso {n}, escenario {k}: {e:?}"))
    };
    let r = get(scenario1(e, c2[0], bob, c1[3], bge, None), 1);
    let d1 = max(&[
        (r.v60_bob, c3[0]),
        (r.v60_ethanol, c3[1]),
        (r.v60_bge, c3[2]),
        (r.volume_percent, c3[3]),
        (r.rho60_bge, c3[4]),
        (r.v_bge, c2[5]),
        (r.rho_bge, c2[6]),
    ]);
    let r = get(scenario2(e, c1[3], Some(bob), c2[5], bge), 2);
    let d2 = max(&[
        (r.v60_ethanol, c4[0]),
        (r.volume_percent, c4[1]),
        (r.rho60_bge, c4[2]),
        (r.v60_bge, c4[3]),
        (r.v60_bob, c4[4]),
        (r.v_bob.unwrap(), c4[5]),
    ]);
    let r = get(scenario3(e, Some(bob), c2[5], c2[6], bge), 3);
    let d3 = max(&[
        (r.v60_ethanol, c5[0]),
        (r.volume_percent / 100.0, c5[1]),
        (r.v60_bob, c5[2]),
        (r.rho60_bob, c5[3]),
        (r.rho60_bge, c5[4]),
        (r.v60_bge, c5[5]),
        (r.v_bob.unwrap(), c5[6]),
    ]);
    [d1, d2, d3]
}

/// Cuatro de los 50 casos, a la última cifra de las tablas.
#[test]
fn annex_c_sample_cases() {
    let cases: [[f64; 37]; 4] = [
        [
            1.0,
            59.5,
            139.0,
            44.0,
            756.0,
            40.5,
            111.0,
            313.0,
            790.0,
            83.0,
            347.0,
            62.790812,
            716.378699,
            41.688942,
            767.46971,
            100.220981,
            101.584908,
            757.760195,
            59.5000003,
            40.5,
            100.2209806,
            40.4107,
            768.07270792,
            -3.1e-07,
            40.5,
            40.410701,
            768.07270833,
            100.2209806,
            59.50000005,
            62.79081173,
            40.5,
            0.40410702,
            59.49998957,
            756.00013253,
            768.07270673,
            100.22098081,
            62.79079975,
        ],
        [
            10.0,
            77.0,
            -5.0,
            124.0,
            734.0,
            23.0,
            90.0,
            316.0,
            791.0,
            117.0,
            93.0,
            73.690369,
            766.965897,
            23.369295,
            778.50018,
            100.272663,
            104.617657,
            714.133753,
            76.9999999,
            23.0,
            100.2726632,
            22.937458,
            745.07844475,
            9e-08,
            23.0,
            22.937459,
            745.07844515,
            100.2726632,
            77.00000006,
            73.69036915,
            23.0,
            0.22937458,
            76.99999868,
            734.00001262,
            745.07844413,
            100.27266335,
            73.69036791,
        ],
        [
            27.0,
            48.0,
            112.0,
            286.0,
            760.0,
            52.0,
            99.0,
            166.0,
            788.0,
            -30.0,
            20.0,
            49.585007,
            735.706265,
            53.191305,
            770.351474,
            100.174221,
            94.528645,
            819.391838,
            48.0000004,
            52.0,
            100.1742214,
            51.909562,
            773.21289754,
            -4.2e-07,
            52.0,
            51.909563,
            773.21289789,
            100.1742214,
            48.00000003,
            49.58500659,
            52.0,
            0.51909563,
            47.99999965,
            760.0000056,
            773.21289784,
            100.17422138,
            49.58500618,
        ],
        [
            41.0,
            73.6,
            84.0,
            351.0,
            766.0,
            26.4,
            -21.0,
            130.0,
            791.0,
            78.0,
            393.0,
            74.570252,
            756.033383,
            25.172152,
            829.583415,
            100.203306,
            101.19657,
            763.464608,
            73.5999998,
            26.4,
            100.203306,
            26.346436,
            771.03244481,
            1.4e-07,
            26.4,
            26.346436,
            771.03244482,
            100.203306,
            73.6,
            74.57025214,
            26.4,
            0.26346436,
            73.59999629,
            766.00003866,
            771.03244455,
            100.20330603,
            74.57024832,
        ],
    ];
    for c in cases {
        for (k, d) in annex_c_case(&c).into_iter().enumerate() {
            assert!(d < 5e-8, "caso {}, escenario {}: {d:.1e}", c[0], k + 1);
        }
    }
}

/// Los 50 casos del Anexo C en los tres escenarios: solo corre donde está el archivo con las
/// tablas (no va en el repo). `ANEXO_C_11_3_4=/ruta cargo test`. Dos excepciones, de la norma:
/// el caso 50 de la Tabla C.4 imprime 18,99354 % de etanol en lugar de 1,899354 (como en C.3 y
/// C.5), y el caso 2 de la Tabla C.5 trae los valores de la octava vuelta, que aún no cumple
/// el criterio de 10⁻⁷.
#[test]
fn annex_c_every_case() {
    let Ok(path) = std::env::var("ANEXO_C_11_3_4") else {
        return;
    };
    let mut n = 0;
    for l in std::fs::read_to_string(path).unwrap().lines() {
        let mut c: Vec<f64> = l.split(' ').map(|x| x.parse().unwrap()).collect();
        if c[0] == 50.0 {
            c[25] /= 10.0;
        }
        for (k, d) in annex_c_case(&c).into_iter().enumerate() {
            let tol = if c[0] == 2.0 && k == 2 { 2e-5 } else { 2e-6 };
            assert!(d < tol, "caso {}, escenario {}: {d:.1e}", c[0], k + 1);
            n += 1;
        }
    }
    println!("{n} escenarios");
}

#[test]
fn annex_c_case_2_prints_the_eighth_iteration() {
    let e = EthanolStream {
        volume: 82.02488,
        at: at(-4.0, 314.0),
        rho60: 789.0,
    };
    let r = scenario3(e, None, 94.608383, 832.410382, at(-34.0, 80.0)).unwrap();
    let BlendingSteps::Three(s) = &r.steps else {
        panic!("sin vueltas")
    };
    near("V60 BOB, vuelta 8", s[7].v60_bob, 14.70024373, 1e-6);
    near("ρ60 BOB, vuelta 8", s[7].rho60_bob_mass, 778.98708423, 5e-5);
    assert!(s[7].convergence > 1e-7);
    // Al cumplir el criterio, la densidad vuelve a la de la Tabla C.1 (779).
    near("ρ60 BOB", r.rho60_bob, 779.0, 1e-3);
}

/// §6.4.2 pasos 7 y 10: con 750 kg/m³ puestos a mano el volumen converge, pero la densidad no
/// cuadra con la masa. Se dice la que sale y no se da resultado.
#[test]
fn scenario_3_base_density_outside_700_800() {
    let (bob, bge) = (at(60.0, 0.0), at(70.0, 10.0));
    let e = EthanolStream {
        volume: 10.0,
        at: at(65.0, 20.0),
        rho60: 790.0,
    };
    let one = scenario1(e, 90.0, bob, 685.0, bge, None).unwrap();
    match scenario3(e, None, one.v_bge, one.rho_bge, bge) {
        Err(BlendingError::BaseDensity(rho)) => assert!((680.0..690.0).contains(&rho), "{rho}"),
        other => panic!("{other:?}"),
    }
    // Con la densidad de la gasolina base, el escenario 2 sí lo resuelve.
    let two = scenario2(e, 685.0, None, one.v_bge, bge).unwrap();
    near("V60 BOB", two.v60_bob, one.v60_bob, 1e-5);
}

#[test]
fn scenarios_reject_impossible_data() {
    let bge = at(57.0, 30.0);
    // Más etanol que mezcla.
    let much = EthanolStream {
        volume: 120.0,
        ..ETHANOL
    };
    assert_eq!(
        scenario2(much, 781.0, None, 99.926, bge),
        Err(BlendingError::NoBase)
    );
    assert_eq!(
        scenario3(much, None, 99.926, 785.0, bge),
        Err(BlendingError::NoBase)
    );
    for v in [0.0, -1.0, f64::NAN] {
        assert!(matches!(
            scenario1(ETHANOL, v, bge, 781.0, bge, None),
            Err(BlendingError::Range(_))
        ));
    }
    assert!(matches!(
        scenario2(ETHANOL, 781.0, None, 99.926, at(400.0, 0.0)),
        Err(BlendingError::Range(_))
    ));
    // Tampoco el escenario 4 extrapola fuera de las temperaturas de MPMS 11.1.
    assert!(scenario4(10.0, 788.0, 753.0, 400.0, 0.0).is_err());
    assert!(scenario4(10.0, 788.0, 753.0, 53.0, 1e6).is_err());
}
